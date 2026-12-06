use crate::template::{Year, all_days, run_multi::run_multi};

pub fn handle(year: Year, is_release: bool) {
    run_multi(&all_days(year).collect(), is_release, false);
}
