use super::pin_claim::PinClaim;
use crate::io::input::DatexInput;
use crate::runtime::Runtime;
use esp_hal::gpio::{Input, InputConfig};

esp_metadata_generated::for_each_gpio! {
    ($n:literal, $gpio:ident $af_in:tt $af_out:tt ([Input] $output:tt)) => {
        impl DatexInput<bool> for esp_hal::peripherals::$gpio<'static> {
            fn init(runtime: &Runtime, callback: impl Fn(bool) -> bool + 'static) {
                let claim = PinClaim::new($n);
                // SAFETY: PinClaim ensures no other input or output uses this pin
                let pin = unsafe { Self::steal() };
                let mut input = Input::new(pin, InputConfig::default());

                runtime.task_manager().register_task(async move {
                    let _claim = claim;

                    let mut is_high = input.is_high();
                    // stops when the shared value no longer exists
                    while callback(is_high) {
                        if is_high {
                            input.wait_for_low().await;
                        } else {
                            input.wait_for_high().await;
                        }
                        is_high = !is_high;
                    }
                });
            }
        }
    };
}
