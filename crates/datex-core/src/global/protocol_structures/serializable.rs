use crate::prelude::*;
use binrw::{BinWrite, io::Cursor};
pub trait Serializable {
    fn to_bytes(&self) -> Vec<u8>;
}

impl<T: BinWrite> Serializable for T
where
    for<'a> T::Args<'a>: Default,
{
    fn to_bytes(&self) -> Vec<u8> {
        let mut writer = Cursor::new(Vec::new());
        self.write_le(&mut writer)
            .expect("Failed to write to buffer");
        writer.into_inner()
    }
}
