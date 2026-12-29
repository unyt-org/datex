use crate::io::input::DatexInput;
use crate::io::output::DatexOutput;
use crate::runtime::Runtime;
use core::marker::PhantomData;

/// Inverts any boolean input or output
pub struct Invert<I>(PhantomData<I>);

impl<I: DatexInput<bool>> DatexInput<bool> for Invert<I> {
    fn init(runtime: &Runtime, callback: impl Fn(bool) -> bool + 'static) {
        I::init(runtime, move |value| callback(!value));
    }
}

impl<O: DatexOutput<bool>> DatexOutput<bool> for Invert<O> {
    fn init(initial_value: &bool, runtime: &Runtime) -> impl Fn(&bool) + 'static {
        let on_update = O::init(if *initial_value { &false } else { &true }, runtime);
        move |value| on_update(&!*value)
    }
}
