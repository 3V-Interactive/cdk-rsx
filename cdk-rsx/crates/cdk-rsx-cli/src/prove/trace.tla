---- MODULE WorkflowTrace ----
EXTENDS @MODULE@, TLC, Sequences
\* The ordinary safety check runs first on the original, unfiltered graph.
\* A monitor observes that same graph. It adds no application transitions.
VARIABLES traceIndex, traceActor
TraceSamples == @SAMPLES@
TraceLength == Len(TraceSamples)
TraceLabels == [i \in 1..TraceLength |-> TraceSamples[i].step]
TraceMatches == [i \in 1..TraceLength |-> Matches(TraceSamples[i])]
TraceInit ==
    /\ @INIT@
    /\ Assert(TraceLabels = TraceSteps, "Missing, reordered or unexpected checkpoints")
    /\ Assert(~TraceMatches[1], "The first checkpoint already matches admission")
    /\ traceActor \in @ACTORS@
    /\ traceIndex = 0

\* A checkpoint matches the post-state of a non-stuttering step. The
\* earliest possible match leaves the longest suffix for the rest.
TraceNext ==
    /\ @NEXT@
    /\ UNCHANGED traceActor
    /\ traceIndex' = IF traceIndex < TraceLength /\ vars' # vars
                        /\ (@SAME@)' /\ TraceMatches'[traceIndex + 1]
                     THEN traceIndex + 1 ELSE traceIndex
TraceSpec == TraceInit /\ [][TraceNext]_<<@VARS@, traceIndex, traceActor>>
TraceIncomplete == traceIndex < TraceLength
====
