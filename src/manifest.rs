use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// OCI Image Manifest V2 schema.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OciManifest {
    pub schema_version: u32,
    pub media_type: String,
    pub config: OciDescriptor,
    pub layers: Vec<OciDescriptor>,
    #[serde(default)]
    pub annotations: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OciDescriptor {
    pub media_type: String,
    pub digest: String,
    pub size: u64,
}

impl OciManifest {
    pub fn parse_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn validate(&self) -> bool {
        self.schema_version == 2 && 
        (self.media_type == "application/vnd.oci.image.manifest.v1+json" || 
         self.media_type == "application/vnd.docker.distribution.manifest.v2+json")
    }
}
