# Store decoded-record cache — batch 11

Work starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualification is pending.

The initial actual-source pilot selects complete FrameRecords, FrameEntry,
BufferedValue, Buffered, get/take/finish and Record constructor/transfer/drop
bodies. It retains real Any/TypeId/downcasts, RefCell borrowing, Box ownership
and Vec growth. A concrete two-byte Row codec and exclusive initialized
four-slot Image supply checked storage/generation effects. Codec, with_encoded,
read_value and native Hylix provider-context bodies are actual selected source;
only the context module's crate-relative import is relocated reversibly.

The actual retained-directory Store Context, Active, native Store loan and
complete Context finish execute through a borrowed-Context adapter. Natural
Context destruction and public Store/frame ownership remain excluded. Two
actual unique Record descriptors stay live while their decoded values are
borrowed; the caller supplies the module-specific descriptor-liveness premise
and retains an actual native Store loan. This does not prove that arbitrary
private cache clients obey that premise.

The growth caller explicitly reserves one entry before adding two records.
It checks actual Vec growth, stable pointee address, pinned value/neighbor
preservation, take refusal while a RefCell value borrow is outstanding, exact
cache-hit read counts and complete clean-cache finalization. The descriptors
are retained in ManuallyDrop; record retirement, nested-owner transfer/reuse,
general codecs/types/history, actual Arena/IC authority and compiler/Wasm
refinement are separate targets rather than inferred from this pilot.

Source reconstruction, pinned tools, independent authored assertions/covers,
normal90-second caps and all default safety/unwinding checks remain mandatory.
The semantic false-address claim shares the complete growth helper with the
positive caller. The exact omitted-flush source control is separate. Generated
translations, logs, receipts, binaries and reports remain ignored for review.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/store_records.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_records
```
