# Rejected collector checkpoint

The driver completed144 samples and verified outputs, source hashes and owned cleanup. Independent source review subsequently found a mutable aliasing defect in the diagnostic collector while constructing its result after timing. This checkpoint is not accepted performance attribution evidence. Raw results and all205 source inputs are preserved unchanged for diagnosis; a corrected collector must be rebuilt and rerun in a separate directory. Production code was not affected.
