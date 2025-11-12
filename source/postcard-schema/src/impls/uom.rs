use crate::{
    schema::{DataModelType, NamedType},
    Schema,
};
pub use uom_v0_37::si::{Dimension, Quantity};

impl<D, U, V> Schema for uom_v0_37::si::Quantity<D, U, V>
where
    D: uom_v0_37::si::Dimension + ?Sized,
    U: uom_v0_37::si::Units<V> + ?Sized,
    V: uom_v0_37::num::Num + uom_v0_37::Conversion<V> + Schema,
{
    const SCHEMA: &'static crate::schema::NamedType = V::SCHEMA;
}
