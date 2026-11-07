// Reversible observations of actual ContextLoan state. These do not construct
// loans or confer permission to a descriptor. The emitted methods and fresh
// storage ownership still execute under every ordinary verifier safety check.
fn observe_split_source(){assert!(context::fixture_loans()==2&&check_no_loans().is_err(),"emitted split enclosing source token covers both raw fields before field owners exist");}
fn observe_split_first(){assert!(context::fixture_loans()==3&&check_no_loans().is_err(),"emitted first field pending token coexists with enclosing raw-source protection");}
fn observe_split_second(){assert!(context::fixture_loans()==4&&check_no_loans().is_err(),"emitted second field pending token coexists with first field owner and source suffix protection");}
fn observe_rebuild_pending(){assert!(context::fixture_loans()==4&&check_no_loans().is_err(),"emitted outer target pending token exists before either source field is consumed");}
fn observe_rebuild_first(){assert!(context::fixture_loans()==4&&check_no_loans().is_err(),"emitted first consumed source token stays live while second source owner remains protected");}
fn observe_rebuild_second(){assert!(context::fixture_loans()==4&&check_no_loans().is_err(),"emitted complete raw record is assembled beneath both nested source tokens and pending target");}
fn observe_empty_split(){assert!(context::fixture_loans()==2&&check_no_loans().is_err(),"emitted empty split retains its real source loan through the branded return construction");}
fn observe_empty_pending(){assert!(context::fixture_loans()==2&&check_no_loans().is_err(),"emitted empty rebuild acquires a real target pending loan before constructing the zero-field record");}
