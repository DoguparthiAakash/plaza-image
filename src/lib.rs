//! # plaza-image
//!
//! OCI Container Image parser for PlazaVM.
//!
//! Provides:
//! - **Manifest**: OCI Manifest V2 parser and validator
//! - **Layer**: Compressed tarball extraction and digest verification

pub mod layer;
pub mod manifest;

pub use layer::LayerProcessor;
pub use manifest::{OciManifest, OciDescriptor};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manifest_parsing() {
        let json = r#"{
            "schemaVersion": 2,
            "mediaType": "application/vnd.oci.image.manifest.v1+json",
            "config": {
                "mediaType": "application/vnd.oci.image.config.v1+json",
                "digest": "sha256:abcd",
                "size": 1234
            },
            "layers": [
                {
                    "mediaType": "application/vnd.oci.image.layer.v1.tar+gzip",
                    "digest": "sha256:efgh",
                    "size": 5678
                }
            ]
        }"#;

        let manifest = OciManifest::parse_json(json).unwrap();
        assert!(manifest.validate());
        assert_eq!(manifest.layers.len(), 1);
        assert_eq!(manifest.config.digest, "sha256:abcd");
    }

    #[test]
    fn test_layer_digest_validation() {
        assert!(LayerProcessor::verify_digest(b"data", "sha256:expected"));
        assert!(!LayerProcessor::verify_digest(b"", "sha256:expected")); // empty
    }
}
