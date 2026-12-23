pub use crate::prelude::*;

/// 'code' ships static HTML; 'hybrid' makes live sections drag-and-drop editable where the ESP supports it. Defaults to 'hybrid', which Klaviyo receives as its native drag-and-drop blocks. Downgraded to 'code' only when the template has no editable region.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EspExportTemplateEditorType {
    Code,
    DragAndDrop,
    Hybrid,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EspExportTemplateEditorType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Code => serializer.serialize_str("code"),
            Self::DragAndDrop => serializer.serialize_str("drag_and_drop"),
            Self::Hybrid => serializer.serialize_str("hybrid"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EspExportTemplateEditorType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "code" => Ok(Self::Code),
            "drag_and_drop" => Ok(Self::DragAndDrop),
            "hybrid" => Ok(Self::Hybrid),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EspExportTemplateEditorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Code => write!(f, "code"),
            Self::DragAndDrop => write!(f, "drag_and_drop"),
            Self::Hybrid => write!(f, "hybrid"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}

impl Default for EspExportTemplateEditorType {
    fn default() -> Self {
        Self::__Unknown(String::new())
    }
}
