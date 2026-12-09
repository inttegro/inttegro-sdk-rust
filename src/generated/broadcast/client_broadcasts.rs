//! Typed Inttegro API resource operations.

#[allow(unused_imports)]
use crate::{
    BalanceSnapshot, Client, CountrySpecifications, CreateFileRequest, FileDownload,
    FulfillUploadRequest, OpenFileLinkRequest, RequestOptions, RequestSpec, Result,
};
/// Operations for Inttegro broadcasts.
#[derive(Clone)]
pub struct Broadcasts {
    client: Client,
}

impl Broadcasts {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Look up a broadcast
    pub async fn lookup(&self, request: &super::LookupRequest) -> Result<super::Detail> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    /// Look up a broadcast with per-request options.
    pub async fn lookup_with_options(
        &self,
        request: &super::LookupRequest,
        options: RequestOptions,
    ) -> Result<super::Detail> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/broadcasts/lookup",
                    operation: "broadcasts.lookup",
                    field: Some("broadcast"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Cancel a broadcast
    pub async fn cancel(&self, request: &super::CancelRequest) -> Result<super::Detail> {
        self.cancel_with_options(request, RequestOptions::default())
            .await
    }
    /// Cancel a broadcast with per-request options.
    pub async fn cancel_with_options(
        &self,
        request: &super::CancelRequest,
        options: RequestOptions,
    ) -> Result<super::Detail> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/broadcasts/cancel",
                    operation: "broadcasts.cancel",
                    field: Some("broadcast"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }
}
