use crate::io::common_impls::invert::Invert;
use crate::io::esp32_impls::pin_claim::PinClaim;
use crate::io::input::DatexInput;
use crate::runtime::Runtime;
use core::marker::PhantomData;
use esp_hal::gpio::{Input, InputConfig, Pull};

/// Input with internal pull-up enabled
pub struct PullUp<P>(PhantomData<P>);
/// Input with internal pull-down enabled
pub struct PullDown<P>(PhantomData<P>);

/// Default high, `true` when pulled low
pub type ActiveLow<P> = Invert<PullUp<P>>;
/// Default low, `true` when pulled high
pub type ActiveHigh<P> = PullDown<P>;

fn watch_pin(runtime: &Runtime, claim: PinClaim, mut input: Input<'static>, callback: impl Fn(bool) -> bool + 'static) {
    runtime.task_manager().register_task(async move {
        let _claim = claim;

        let mut is_high = input.is_high();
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

macro_rules! impl_gpio_input {
    ($ty:ty, $n:literal, $gpio:ident, $pull:expr) => {
        impl DatexInput<bool> for $ty {
            fn init(runtime: &Runtime, callback: impl Fn(bool) -> bool + 'static) {
                let claim = PinClaim::new($n);
                // SAFETY: PinClaim ensures no other input or output uses the pin
                let pin = unsafe { esp_hal::peripherals::$gpio::steal() };
                let input = Input::new(pin, InputConfig::default().with_pull($pull));
                watch_pin(runtime, claim, input, callback);
            }
        }
    };
}

esp_metadata_generated::for_each_gpio! {
    ($n:literal, $gpio:ident $af_in:tt $af_out:tt ([Input] $output:tt)) => {
        impl_gpio_input!(esp_hal::peripherals::$gpio<'static>, $n, $gpio, Pull::None);
        impl_gpio_input!(PullUp<esp_hal::peripherals::$gpio<'static>>, $n, $gpio, Pull::Up);
        impl_gpio_input!(PullDown<esp_hal::peripherals::$gpio<'static>>, $n, $gpio, Pull::Down);
    };
}
