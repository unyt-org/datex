use crate::traits::datex_native_only_structural::DatexNativeOnlyStructural;
use crate::traits::datex_native_structural::DatexNativeStructural;
use crate::values::core_values::instant::Instant;

impl DatexNativeStructural for Instant {}
impl DatexNativeOnlyStructural for Instant {}
