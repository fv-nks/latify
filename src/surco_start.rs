//! How long a start takes, told in the log: what each step waited for shows
//! which one to look at when a computer opens the app slowly.

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static BEGAN: OnceLock<Instant> = OnceLock::new();
static REACHED: Mutex<Vec<&str>> = Mutex::new(Vec::new());

/// The process has just begun.
pub fn begin() {
    BEGAN.get_or_init(Instant::now);
}

/// Tells the first time a step is reached, and only in a run that began.
pub fn reached(step: &'static str) {
    let Some(began) = BEGAN.get() else {
        return;
    };
    let mut reached = REACHED.lock().unwrap_or_else(|lock| lock.into_inner());
    if !reached.contains(&step) {
        reached.push(step);
        log::info!("Start: {step} after {} ms", began.elapsed().as_millis());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_is_told_once() {
        begin();
        reached("a test step");
        reached("a test step");
        let steps = REACHED.lock().unwrap();
        assert_eq!(
            steps.iter().filter(|step| **step == "a test step").count(),
            1
        );
    }
}
