use std::any::Any;

use crate::{ActionRunError, ActionRunResult, ObjectError};

#[macro_export]
macro_rules! implement_set_property {
    (
        for $object_type:ident with $property_enum:ty,
        $(
            $property_variant:ident => $($field:ident).+ as $field_type:ty
        ),*
    ) => {
        mod property {
            use super::*;
            use $crate::{ActionRunResult, ActionRunError, ObjectPropertyDelegate, ObjectPropertyValue, ObjectError};

            impl ObjectPropertyDelegate for $object_type {

                type Key = $property_enum;

                fn set_property(
                    &mut self,
                    key: Self::Key,
                    value: impl Into<ObjectPropertyValue>,
                ) -> Result<ActionRunResult, ActionRunError> {
                    let value = value.into();

                    match key {
                        $(
                            <$property_enum>::$property_variant => {
                                self.$($field).+ = match value {
                                    ObjectPropertyValue::String(s) => s.parse::<$field_type>().map_err(|_| {
                                        ActionRunError::ObjectError(ObjectError::ObjectSetValueInvalid(
                                            key.to_string(),
                                            s,
                                        ))
                                    })?,
                                    ObjectPropertyValue::Any(a) => *(a.downcast::<$field_type>().map_err(|value| {
                                        ActionRunError::ObjectError(ObjectError::ObjectSetValueInvalidAny(
                                            key.to_string(),
                                            value,
                                        ))
                                    }))?
                                }
                            }
                        ),*
                    };

                    Ok(ActionRunResult::new())
                }

                fn get_property(
                    &self,
                    key: Self::Key,
                ) -> Result<String, ActionRunError> {
                    match key {
                        $(
                            <$property_enum>::$property_variant => {
                                Ok(self.$($field).+.to_string())
                            }
                        ),*
                    }
                }
            }
        }
    };
}

pub enum ObjectPropertyValue {
    String(String),
    Any(Box<dyn Any>),
}

impl From<String> for ObjectPropertyValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl<T: Any> From<Box<T>> for ObjectPropertyValue {
    fn from(value: Box<T>) -> Self {
        Self::Any(value)
    }
}

pub trait ObjectPropertyDelegate: 'static {
    type Key: std::str::FromStr + std::fmt::Display;

    fn set_property(
        &mut self,
        key: Self::Key,
        value: impl Into<ObjectPropertyValue>,
    ) -> Result<ActionRunResult, ActionRunError>;

    fn get_property(&self, key: Self::Key) -> Result<String, ActionRunError>;
}

pub(super) trait ObjectPropertyStringDelegate: 'static {
    fn set_property_string(
        &mut self,
        key: String,
        value: impl Into<ObjectPropertyValue>,
    ) -> Result<ActionRunResult, ActionRunError>;

    fn get_property_string(&self, key: String) -> Result<String, ActionRunError>;
}

impl<T: ObjectPropertyDelegate> ObjectPropertyStringDelegate for T {
    fn set_property_string(
        &mut self,
        key: String,
        value: impl Into<ObjectPropertyValue>,
    ) -> Result<ActionRunResult, ActionRunError> {
        let key = key
            .parse()
            .map_err(|_| ActionRunError::ObjectError(ObjectError::ObjectSetKeyInvalid(key)))?;

        self.set_property(key, value)
    }

    fn get_property_string(&self, key: String) -> Result<String, ActionRunError> {
        let key = key
            .parse()
            .map_err(|_| ActionRunError::ObjectError(ObjectError::ObjectSetKeyInvalid(key)))?;

        self.get_property(key)
    }
}
