use super::pin_claim::PinClaim;
use crate::io::output::DatexOutput;
use crate::runtime::Runtime;
use core::cell::RefCell;
use esp_hal::gpio::{Level, Output, OutputConfig};

esp_metadata_generated::for_each_gpio! {
    ($n:literal, $gpio:ident $af_in:tt $af_out:tt ([Input] [Output])) => {
        impl DatexOutput<bool> for esp_hal::peripherals::$gpio<'static> {
            fn init(initial_value: &bool, runtime: &Runtime) -> impl Fn(&bool) + 'static {
                let claim = PinClaim::new($n);
                // SAFETY: PinClaim ensures no other input or output uses this pin
                let pin = unsafe { Self::steal() };
                let level = Level::from(*initial_value);
                let output = RefCell::new((Output::new(pin, level, OutputConfig::default()), claim));

                move |value| output.borrow_mut().0.set_level(Level::from(*value))
            }
        }
    };
}
