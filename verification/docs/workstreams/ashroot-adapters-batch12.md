# Ashroot owning adapters and callbacks, batch 12

Qualification is pending at SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The first cut selects the exact
Nyxus fused `RowStorage::edit_with` and `remove_with` bodies, actual SDK Map and
Box wrapper bodies and actual standard BTreeMap Entry operations. The allocator
and admission marker are explicitly specialized to Global/GlobalData; this is
not retained allocation or a NyxusData admission theorem. Owning byte payloads
and natural Drop distinguish mode/factory refusal, installation, displaced-owner
disposal and independent neighbor lifetime. Complete database/index/Store and
physical backend refinements remain open. Minima public buffer-release work is
separate; its primitive `with_minima` intentionally retains `Context.buffer`.
