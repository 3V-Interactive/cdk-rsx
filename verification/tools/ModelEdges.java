import java.io.BufferedWriter;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.ArrayDeque;
import java.util.HashMap;
import java.util.Hashtable;
import java.util.Set;

import tla2sany.explorer.ExploreNode;
import tla2sany.explorer.ExplorerVisitor;
import tla2sany.semantic.LevelConstants;
import tla2sany.semantic.OpDefNode;
import tlc2.output.EC;
import tlc2.output.MP;
import tlc2.output.MPRecorder;
import tlc2.tool.Action;
import tlc2.tool.EvalControl;
import tlc2.tool.INextStateFunctor;
import tlc2.tool.TLCState;
import tlc2.tool.impl.FastTool;
import tlc2.util.Context;
import tlc2.util.FP64;
import tlc2.value.IValue;
import tlc2.value.RandomEnumerableValues;
import tlc2.value.impl.BoolValue;
import tlc2.value.impl.FcnLambdaValue;
import tlc2.value.impl.FcnRcdValue;
import tlc2.value.impl.IntValue;
import tlc2.value.impl.RecordValue;
import tlc2.value.impl.StringValue;
import tlc2.value.impl.TupleValue;

// A second, finite traversal of the staged Safety.cfg relation using TLC 1.7.4.
// The ordinary TLC run owns all safety, liveness and witness checks.
final class ModelEdges implements INextStateFunctor {
    private static final int MAX_ROW = 1 << 20;
    private static final int MAX_BYTES = 256 << 20;
    private static final int MAX_DEPTH = 64;
    private static final Set<String> EXTERNAL = Set.of("RandomElement", "JavaTime", "TLCGet", "TLCSet");

    private record Node(int id, TLCState state) {}

    private final FastTool tool;
    private final OpDefNode projection;
    private final BufferedWriter output;
    private final long generated;
    private final int distinct;
    private final HashMap<Long, Node> seen = new HashMap<>();
    private final ArrayDeque<Node> pending = new ArrayDeque<>();
    private Node current;
    private long rows;
    private long bytes;

    private ModelEdges(String module, String name, BufferedWriter output, long generated, int distinct) {
        this.output = output;
        this.generated = generated;
        this.distinct = distinct;
        tool = new FastTool(module, "Safety");
        if (tool.hasStateOrActionConstraints() || tool.hasSymmetry() || tool.getViewSpec() != null) {
            throw new IllegalArgumentException("Edge export requires an unconstrained model without SYMMETRY or VIEW");
        }
        var root = tool.getSpecProcessor().getRootModule();
        projection = root.getOpDef(name);
        if (projection == null || projection.getArity() != 0 || tool.lookup(projection) != projection ||
                (projection.getLevel() != LevelConstants.VariableLevel &&
                 projection.getLevel() != LevelConstants.ActionLevel)) {
            throw new IllegalArgumentException("Expected a nullary state or action projection operator " +
                    name + " without a configuration override");
        }
        checkOperators(name);
    }

    private void checkOperators(String name) {
        // A second pass could visit different edges with identical state counts.
        // Follow SANY references through helpers and module instances.
        var cfg = tool.getModelConfig();
        var operators = cfg.configDefinesSpecification()
                ? new String[] {cfg.getSpec(), name} : new String[] {cfg.getInit(), cfg.getNext(), name};
        var visited = new Hashtable<Integer, ExploreNode>();
        var check = new ExplorerVisitor() {
            @Override public void preVisit(ExploreNode node) {
                if (!(node instanceof OpDefNode op)) return;
                var source = op.getSource();
                var owner = source.getOriginallyDefinedInModuleNode();
                if (owner == null) return;
                var module = owner.getName().toString();
                var operator = source.getName().toString();
                if (module.equals("Randomization") || (module.equals("TLC") && EXTERNAL.contains(operator))) {
                    throw new IllegalArgumentException("Cannot replay " + module + "!" + operator);
                }
            }
        };
        var root = tool.getSpecProcessor().getRootModule();
        for (String operator : operators) root.getOpDef(operator).walkGraph(visited, check);
    }

    private int visit(TLCState state) {
        if (!state.allAssigned()) throw new IllegalStateException("Incomplete replay state");
        if (++rows > generated) throw new IllegalStateException("Replay exceeds TLC generated count");
        var node = new Node(seen.size(), state);
        var prior = seen.putIfAbsent(state.fingerPrint(), node);
        if (prior != null) {
            if (!state.equals(prior.state())) throw new IllegalStateException("TLC state fingerprint collision");
            return prior.id();
        }
        if (seen.size() > distinct) throw new IllegalStateException("Replay exceeds TLC distinct count");
        pending.add(node);
        return node.id();
    }

    // Keep all generated initials and successors. Only queue insertion is deduplicated.
    @Override public Object addElement(TLCState initial) {
        row(null, visit(initial), "Init", null);
        return this;
    }

    @Override public Object addElement(TLCState before, Action action, TLCState after) {
        int to = visit(after);
        var value = tool.eval(projection.getBody(), Context.Empty, before, after, EvalControl.Clear);
        row(current.id(), to, action.getName().toString(), value);
        return this;
    }

    private void run() {
        tool.getInitStates(this);
        if (pending.isEmpty()) throw new IllegalStateException("Replay has no initial states");
        while (!pending.isEmpty()) {
            current = pending.remove();
            long start = rows;
            tool.getNextStates(this, current.state());
            if (start == rows) throw new IllegalStateException("Replay deadlock at state " + current.id());
        }
        if (rows != generated || seen.size() != distinct) {
            throw new IllegalStateException("Replay differs from TLC: " + rows + " generated, " +
                    seen.size() + " distinct, expected " + generated + " and " + distinct);
        }
    }

    private void row(Integer from, int to, String action, IValue observation) {
        var line = new StringBuilder("{\"from\":").append(from).append(",\"to\":").append(to);
        quote(line.append(",\"action\":"), action);
        line.append(",\"observation\":");
        if (from == null) line.append("null");
        else encode(line, observation, 0);
        line.append("}\n");
        checkSize(line);
        bytes += line.length();
        if (bytes > MAX_BYTES) throw new IllegalArgumentException("Edge export exceeds 256 MiB");
        try {
            output.write(line.toString());
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    private static void checkSize(StringBuilder line) {
        if (line.length() > MAX_ROW) throw new IllegalArgumentException("Edge row exceeds 1 MiB");
    }

    // Emit ASCII JSON so the byte limit includes escapes and each row occupies one line.
    private static void quote(StringBuilder line, String text) {
        line.append('"');
        for (int i = 0; i < text.length(); i++) {
            checkSize(line);
            char c = text.charAt(i);
            if (c < ' ' || c > '~') {
                line.append("\\u").append(java.util.HexFormat.of().toHexDigits(c));
            } else {
                if (c == '"' || c == '\\') line.append('\\');
                line.append(c);
            }
        }
        line.append('"');
    }

    private static void encode(StringBuilder line, IValue value, int depth) {
        checkSize(line);
        // Materialize a lazy function first so EXCEPT updates survive conversion.
        if (value instanceof FcnLambdaValue f) {
            if (f.size() > MAX_ROW) throw new IllegalArgumentException("Function exceeds edge row limit");
            value = f.toFcnRcd();
        }
        if (value instanceof FcnRcdValue f) {
            var tuple = f.toTuple();
            value = tuple != null ? tuple : f.toRcd();
            if (value == null) throw new IllegalArgumentException("Project functions as sequences or records");
        }
        if (value instanceof BoolValue b) line.append(b.val);
        else if (value instanceof IntValue i) line.append(i.val);
        else if (value instanceof StringValue s) quote(line, s.val.toString());
        else if (depth >= MAX_DEPTH) throw new IllegalArgumentException("Edge observation exceeds 64 levels");
        else if (value instanceof TupleValue t) {
            line.append('[');
            for (int i = 0; i < t.elems.length; i++) {
                if (i != 0) line.append(',');
                encode(line, t.elems[i], depth + 1);
            }
            line.append(']');
        } else if (value instanceof RecordValue r) {
            r.normalize(); // Reject duplicate keys before producing a JSON object.
            line.append('{');
            for (int i = 0; i < r.names.length; i++) {
                if (i != 0) line.append(',');
                quote(line, r.names[i].toString());
                encode(line.append(':'), r.values[i], depth + 1);
            }
            line.append('}');
        } else {
            throw new IllegalArgumentException("Unsupported projection value " + value.getClass().getSimpleName());
        }
    }

    private static void export(String[] args) throws IOException {
        FP64.Init(0);
        RandomEnumerableValues.setSeed(1);
        // TLC can warn and leave the old value intact on a mistyped EXCEPT.
        MP.setRecorder(new MPRecorder() {
            @Override public void record(int code, Object... details) {
                if (code == EC.TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD) {
                    throw new IllegalArgumentException("EXCEPT references a missing field at " + details[0]);
                }
            }
        });
        var path = Path.of(args[2]);
        var output = Files.newBufferedWriter(path, StandardOpenOption.CREATE_NEW);
        try (output) {
            new ModelEdges(args[0], args[1], output, Long.parseLong(args[3]), Integer.parseInt(args[4])).run();
        } catch (Throwable failure) {
            Files.delete(path);
            throw failure;
        }
    }

    public static void main(String[] args) {
        try {
            export(args);
        } catch (Exception failure) {
            var message = failure.getMessage();
            System.err.println("Error: " + (message == null ? failure.getClass().getName() : message));
            System.exit(1);
        }
    }
}
