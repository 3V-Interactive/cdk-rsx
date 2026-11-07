# Store natural completion — batch 12

Work starts at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This is an ongoing feasibility
investigation; no qualification is claimed yet.

The initial cut uses complete actual execute_write, Context.finish and
FrameRecords.finish with one actual boxed clean decoded Row. The supplied
retained-directory Store projection excludes native-only Core/BTreeMap;
Global supplies allocation and native TLS supplies frame controls. Context,
Store and the directory end by natural destruction. The cache's decoded-value
publication suffix supplies its initial nonempty state. No provider is needed
for this clean snapshot. This first diagnostic does not establish public
Hylix module admission, decoding, dirty publication or pending retirement.

The unchanged Kani safety checks, unwind4 and 90-second cap apply. Generated
original outputs remain ignored for independent review. Product source is
unchanged; native execution is never promoted to the missing formal theorem.
