import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.PrintStream;

import vmm.algs.BinaryCTWPredictor;
import vmm.algs.DCTWPredictor;
import vmm.algs.LZ78Predictor;
import vmm.algs.LZmsPredictor;
import vmm.algs.PPMCPredictor;
import vmm.algs.PSTPredictor;
import vmm.algs.com.colloquial.arithcode.ByteBuffer;
import vmm.algs.com.colloquial.arithcode.PPMNode;
import vmm.algs.ctw.VolfNode;
import vmm.algs.oppm.OfflinePPMModel;
import vmm.pred.VMMPredictor;
import vmm.util.DefaultContext;

/**
 * Next-symbol prediction with the predictors of the VMM package of
 * Begleiter, El-Yaniv and Yona ("On Prediction Using Variable Order Markov
 * Models", JAIR 2004). This file only drives that package: it contains no
 * prediction algorithm.
 *
 * The package trains a model on a sequence -- learn(sequence) -- and then
 * gives the probability of a symbol after a context -- predict(symbol,
 * context). The guess for the next symbol is the symbol with the largest
 * probability (the smallest such symbol in a tie). Three ways of using it:
 *
 *   retrain:RATIO   A new model is trained on the whole past whenever the
 *                   past has grown by the factor RATIO since the last
 *                   training, and is asked with the last CONTEXT symbols as
 *                   context. With RATIO = 1 every guess comes from a model
 *                   trained on everything seen so far: this is the package
 *                   used online, at a quadratic cost. Works for all six
 *                   algorithms.
 *   online          The same guesses as retrain:1 at a linear cost, for the
 *                   two algorithms whose models grow one symbol at a time:
 *                   ppmc and bctw. The package does not offer this use
 *                   (asking a question moves the model's context), so the
 *                   driver puts the context back to the true past before
 *                   every question and every lesson; see OnlinePpm and
 *                   OnlineBinaryCtw. That the guesses agree with retrain:1
 *                   is checked by bench/drivers/check.sh.
 *   halves          The protocol of the JAIR study: train on the first half,
 *                   then the average log-loss of the second half, by the
 *                   package's own logEval. Prints "N_TRAIN N_TEST LOSS" and
 *                   no guesses; it is here to compare with the published
 *                   table.
 *
 * Usage: java VmmDriver ALGORITHM ORDER MODE CONTEXT
 *   ALGORITHM: ppmc | dctw | bctw | lz78 | lzms | pst
 *   ORDER: the bound on the context length. For bctw it is counted in bits;
 *          for lzms it is the parameter M, and S = 0; lz78 ignores it.
 *
 * Standard input, one sequence per line:   SIGMA N s_0 s_1 ... s_{N-1}
 * Standard output, two lines per sequence: g_0 g_1 ... g_{N-1}
 *                                          # bits B failures F
 * where g_t is the guess for s_t made from s_0 ... s_{t-1}, or -1 when there
 * is none (always at t = 0, and whenever the package fails); B is the
 * log-loss of the sequence, in bits, with log2(SIGMA) charged where there is
 * no guess; and F counts the failures of the package.
 */
public final class VmmDriver {

  private static final double LOG_2 = Math.log(2.0);

  /** A way of using a model. */
  private interface Guesser {
    /** The probabilities of the symbols at position t, from x[0 .. t-1]; null when there are none. */
    double[] distribution(int[] x, int t);

    /** The symbol x[t] is revealed. */
    void reveal(int[] x, int t);
  }

  private static VMMPredictor fresh(String algorithm, int sigma, int order) {
    switch (algorithm) {
      case "ppmc": {
        PPMCPredictor p = new PPMCPredictor();
        p.init(sigma, order);
        return p;
      }
      case "dctw": {
        DCTWPredictor p = new DCTWPredictor();
        p.init(sigma, order);
        return p;
      }
      case "bctw": {
        BinaryCTWPredictor p = new BinaryCTWPredictor();
        p.init(sigma, order);
        return p;
      }
      case "lz78": {
        LZ78Predictor p = new LZ78Predictor();
        p.init(sigma);
        return p;
      }
      case "lzms": {
        LZmsPredictor p = new LZmsPredictor();
        p.init(sigma, order, 0);
        return p;
      }
      case "pst": {
        // The parameters of the usage example of the package.
        PSTPredictor p = new PSTPredictor();
        p.init(sigma, 0.001, 0.0, 0.0001, 1.05, order);
        return p;
      }
      default:
        throw new IllegalArgumentException("unknown algorithm " + algorithm);
    }
  }

  private static String text(int[] x, int from, int to) {
    StringBuilder s = new StringBuilder(Math.max(0, to - from));
    for (int i = Math.max(0, from); i < to; i++) {
      s.append((char) x[i]);
    }
    return s.toString();
  }

  /** The package as it is meant to be used: train, then ask. */
  private static final class Retrained implements Guesser {
    private final String algorithm;
    private final int sigma;
    private final int order;
    private final double ratio;
    private final int contextLength;
    private VMMPredictor model;
    private int nextTraining = 1;

    Retrained(String algorithm, int sigma, int order, double ratio, int contextLength) {
      this.algorithm = algorithm;
      this.sigma = sigma;
      this.order = order;
      this.ratio = ratio;
      this.contextLength = contextLength;
    }

    public double[] distribution(int[] x, int t) {
      if (t >= nextTraining) {
        nextTraining = Math.max(t + 1, (int) Math.ceil(t * ratio));
        model = null;
        try {
          VMMPredictor m = fresh(algorithm, sigma, order);
          m.learn(text(x, 0, t));
          model = m;
        } catch (RuntimeException e) {
          return null;
        }
      }
      if (model == null) {
        return null;
      }
      String context = text(x, t - contextLength, t);
      double[] p = new double[sigma];
      try {
        for (int a = 0; a < sigma; a++) {
          p[a] = model.predict(a, context);
        }
      } catch (RuntimeException e) {
        return null;
      }
      return p;
    }

    public void reveal(int[] x, int t) {
    }
  }

  /**
   * PPM-C taught one symbol at a time. The model of the package keeps, next
   * to its counts, a position: the last symbols it was given and the node of
   * the context it will predict from. Lessons need the position that the
   * previous lessons left; questions move it, and never touch the counts. So
   * the position is saved before the questions of a round and put back after
   * them. The questions themselves are asked exactly as PPMCPredictor.predict
   * asks them (clear the context, run through the context, ask), the first
   * one of a round from the position in which a newly trained model answers
   * its first question.
   */
  private static final class OnlinePpm extends OfflinePPMModel implements Guesser {
    private final int sigma;
    private final int contextLength;

    OnlinePpm(int sigma, int order, int contextLength) {
      super(order, sigma);
      this.sigma = sigma;
      this.contextLength = contextLength;
      // The first question ever asked of a model resets its position (see
      // OfflinePPMModel.predict); the driver does that itself, every round.
      predict(0);
      _buffer = new ByteBuffer(_maxContextLength + 1);
      _contextLength = 0;
      _contextNode = null;
    }

    public double[] distribution(int[] x, int t) {
      ByteBuffer buffer = _buffer;
      int length = _contextLength;
      PPMNode node = _contextNode;
      // As in the first question to a newly trained model.
      _buffer = new ByteBuffer(_maxContextLength + 1);
      _contextLength = 0;
      _contextNode = null;
      double[] p = new double[sigma];
      for (int a = 0; a < sigma; a++) {
        // As in PPMCPredictor.predict.
        clearContext();
        for (int i = Math.max(0, t - contextLength); i < t; i++) {
          predict(x[i]);
        }
        p[a] = predict(a);
      }
      _buffer = buffer;
      _contextLength = length;
      _contextNode = node;
      return p;
    }

    public void reveal(int[] x, int t) {
      use(x[t]);
    }
  }

  /**
   * Binary CTW taught one symbol at a time: the tree of the package
   * (VolfNode), with the symbols split into bits as BinaryCTWPredictor splits
   * them, and with the context -- the last bits of the true past, followed
   * by the bits of the symbol asked about -- built by the driver for every
   * question, since asking the package's own model moves its context.
   */
  private static final class OnlineBinaryCtw implements Guesser {
    private static final int KT_ALPHA = 2; // as in BinaryCTWPredictor
    private final int sigma;
    private final int depth;
    private final int bits;
    private final VolfNode root = new VolfNode();

    OnlineBinaryCtw(int sigma, int depth) {
      this.sigma = sigma;
      this.depth = depth;
      // The expression of BinaryCTWPredictor.init.
      this.bits = (int) Math.ceil(-Math.log(sigma) * -(1 / Math.log(2.0)));
      root.init(2, KT_ALPHA);
    }

    /** The context after x[0 .. t-1] and the `length` highest bits of the symbol `prefix`. */
    private DefaultContext context(int[] x, int t, int prefix, int length) {
      DefaultContext c = new DefaultContext(depth);
      int symbols = bits == 0 ? 0 : Math.min(t, (depth + bits - 1) / bits);
      for (int i = t - symbols; i < t; i++) {
        for (int b = bits - 1; b >= 0; b--) {
          c.add((x[i] >> b) & 1);
        }
      }
      for (int b = bits - 1; b >= bits - length; b--) {
        c.add((prefix >> b) & 1);
      }
      return c;
    }

    /** Multiplies the probabilities of all symbols that begin with the given bits. */
    private void descend(int[] x, int t, int prefix, int length, double q, double[] p) {
      if (length == bits) {
        if (prefix < sigma) {
          p[prefix] = q;
        }
        return;
      }
      int bit = bits - 1 - length;
      if (prefix >= sigma) {
        return;
      }
      double zero = root.predict(0, context(x, t, prefix, length).getIterator());
      double one = root.predict(1, context(x, t, prefix, length).getIterator());
      descend(x, t, prefix, length + 1, q * zero, p);
      descend(x, t, prefix | (1 << bit), length + 1, q * one, p);
    }

    public double[] distribution(int[] x, int t) {
      double[] p = new double[sigma];
      descend(x, t, 0, 0, 1.0, p);
      return p;
    }

    public void reveal(int[] x, int t) {
      for (int length = 0; length < bits; length++) {
        int bit = (x[t] >> (bits - 1 - length)) & 1;
        root.learn(bit, context(x, t, x[t], length).getIterator());
      }
    }
  }

  private static Guesser guesser(String algorithm, int sigma, int order, String mode, int contextLength) {
    if (mode.equals("online")) {
      switch (algorithm) {
        case "ppmc":
          return new OnlinePpm(sigma, order, contextLength);
        case "bctw":
          return new OnlineBinaryCtw(sigma, order);
        default:
          throw new IllegalArgumentException("only ppmc and bctw learn one symbol at a time");
      }
    }
    if (mode.startsWith("retrain:")) {
      double ratio = Double.parseDouble(mode.substring(mode.indexOf(':') + 1));
      return new Retrained(algorithm, sigma, order, ratio, contextLength);
    }
    throw new IllegalArgumentException("unknown mode " + mode);
  }

  public static void main(String[] args) throws IOException {
    String algorithm = args[0];
    int order = Integer.parseInt(args[1]);
    String mode = args[2];
    int contextLength = Integer.parseInt(args[3]);
    BufferedReader in = new BufferedReader(new InputStreamReader(System.in));
    PrintStream out = new PrintStream(System.out, false);
    String line;
    while ((line = in.readLine()) != null) {
      String[] fields = line.trim().split("\\s+");
      int sigma = Integer.parseInt(fields[0]);
      int n = Integer.parseInt(fields[1]);
      int[] x = new int[n];
      for (int t = 0; t < n; t++) {
        x[t] = Integer.parseInt(fields[2 + t]);
      }
      if (mode.equals("halves")) {
        int half = n / 2;
        VMMPredictor model = fresh(algorithm, sigma, order);
        model.learn(text(x, 0, half));
        double loss = model.logEval(text(x, half, n)) / (n - half);
        out.println(half + " " + (n - half) + " " + loss);
        out.flush();
        continue;
      }
      Guesser guesser = guesser(algorithm, sigma, order, mode, contextLength);
      StringBuilder guesses = new StringBuilder(2 * n);
      double uniform = Math.log(sigma) / LOG_2;
      double bits = 0.0;
      long failures = 0;
      for (int t = 0; t < n; t++) {
        int guess = -1;
        double[] p = t == 0 ? null : guesser.distribution(x, t);
        if (p == null) {
          bits += uniform;
          if (t > 0) {
            failures++;
          }
        } else {
          double best = -1.0;
          for (int a = 0; a < sigma; a++) {
            if (p[a] > best) {
              best = p[a];
              guess = a;
            }
          }
          bits -= Math.log(p[x[t]]) / LOG_2;
        }
        guesses.append(guess).append(' ');
        guesser.reveal(x, t);
      }
      out.println(guesses.toString().trim());
      out.println("# bits " + bits + " failures " + failures);
      out.flush();
    }
  }
}
