#[cdk_rsx::root(
    runtime = || {
        cdk_rsx_timers::set_timer(std::time::Duration::from_nanos(1), async {
            crate::root::with(|root| {
                root.edit(|m| {
                    m.timer_ticks += 1;
                    Ok(())
                })
            });
        });
    },
)]
pub mod memory;
