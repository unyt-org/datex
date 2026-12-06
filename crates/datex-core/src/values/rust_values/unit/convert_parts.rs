use crate::traits::convert_parts::{FromParts, HasPartsKind, IntoParts};

impl HasPartsKind for () {}
impl IntoParts for () {}
impl FromParts for () {}
