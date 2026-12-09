//! Typed Inttegro API resource operations.

#[allow(unused_imports)]
use crate::{
    BalanceSnapshot, Client, CountrySpecifications, CreateFileRequest, FileDownload,
    FulfillUploadRequest, OpenFileLinkRequest, RequestOptions, RequestSpec, Result,
};
/// Operations for Inttegro otp.
#[derive(Clone)]
pub struct Otp {
    client: Client,
}

impl Otp {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Initiate OTP transaction
    pub async fn initiate(&self, request: &super::InitiateRequest) -> Result<super::Transaction> {
        self.initiate_with_options(request, RequestOptions::default())
            .await
    }
    /// Initiate OTP transaction with per-request options.
    pub async fn initiate_with_options(
        &self,
        request: &super::InitiateRequest,
        options: RequestOptions,
    ) -> Result<super::Transaction> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/otp/initiate",
                    operation: "otp.initiate",
                    field: Some("transaction"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Verify OTP token
    pub async fn verify(&self, request: &super::VerifyRequest) -> Result<super::Verification> {
        self.verify_with_options(request, RequestOptions::default())
            .await
    }
    /// Verify OTP token with per-request options.
    pub async fn verify_with_options(
        &self,
        request: &super::VerifyRequest,
        options: RequestOptions,
    ) -> Result<super::Verification> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/otp/verify",
                    operation: "otp.verify",
                    field: None,
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Lookup OTP transaction
    pub async fn lookup(&self, request: &super::LookupRequest) -> Result<super::Transaction> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    /// Lookup OTP transaction with per-request options.
    pub async fn lookup_with_options(
        &self,
        request: &super::LookupRequest,
        options: RequestOptions,
    ) -> Result<super::Transaction> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/otp/lookup",
                    operation: "otp.lookup",
                    field: Some("transaction"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }
}
