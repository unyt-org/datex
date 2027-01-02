use core::sync::atomic::{AtomicBool, Ordering};

const MAX_PINS: usize = 64;
static USED_PINS: [AtomicBool; MAX_PINS] = [const { AtomicBool::new(false) }; MAX_PINS];

/// Marks a GPIO as used
pub struct PinClaim(u8);

impl PinClaim {
    /// Panics if the pin is already bound to an input or output
    #[track_caller]
    pub fn new(pin: u8) -> Self {
        let used = &USED_PINS[pin as usize];
        if used.load(Ordering::Relaxed) {
            panic!("GPIO{} is already bound to another input or output", pin);
        }
        used.store(true, Ordering::Relaxed);
        PinClaim(pin)
    }
}

impl Drop for PinClaim {
    fn drop(&mut self) {
        USED_PINS[self.0 as usize].store(false, Ordering::Relaxed);
    }
}
