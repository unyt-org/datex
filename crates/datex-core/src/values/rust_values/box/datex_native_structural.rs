use crate::prelude::*;
use crate::traits::classification::Classification;
use crate::traits::datex_native_only_structural::DatexNativeOnlyStructural;
use crate::traits::datex_native_structural::DatexNativeStructural;
use crate::traits::get_datex_type::GetDatexType;

/// If `T` implements [DatexNativeStructural], then `Box<T>` also implements
/// [DatexNativeStructural].
impl<T: DatexNativeStructural + GetDatexType + Classification> DatexNativeStructural for Box<T> {}

/// If `T` implements [DatexNativeOnlyStructural], then `Box<T>` also implements
/// [DatexNativeOnlyStructural].
impl<T: DatexNativeOnlyStructural + GetDatexType + Classification> DatexNativeOnlyStructural for Box<T> {}
