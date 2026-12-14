#![allow(clippy::derive_partial_eq_without_eq)]
pub mod blockscout {
    pub mod fluent_verifier {
        // Generated Tonic APIs require returning `tonic::Status` by value.
        #[allow(clippy::result_large_err)]
        pub mod v1 {
            include!(concat!(
                env!("OUT_DIR"),
                "/blockscout.fluent_verifier.v1.rs"
            ));
        }
    }
}
