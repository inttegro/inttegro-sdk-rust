//! Typed Inttegro API resource operations.

#[allow(unused_imports)]
use crate::{
    BalanceSnapshot, Client, CountrySpecifications, CreateFileRequest, FileDownload,
    FulfillUploadRequest, OpenFileLinkRequest, RequestOptions, RequestSpec, Result,
};
/// Operations for Inttegro chimes.
#[derive(Clone)]
pub struct Chimes {
    client: Client,
}

impl Chimes {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Send a Chime
    pub async fn send(&self, request: &super::SendRequest) -> Result<super::Chime> {
        self.send_with_options(request, RequestOptions::default())
            .await
    }
    /// Send a Chime with per-request options.
    pub async fn send_with_options(
        &self,
        request: &super::SendRequest,
        options: RequestOptions,
    ) -> Result<super::Chime> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/chimes/send",
                    operation: "chimes.send",
                    field: Some("chime"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Look up a Chime
    pub async fn lookup(&self, request: &super::LookupRequest) -> Result<super::Chime> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    /// Look up a Chime with per-request options.
    pub async fn lookup_with_options(
        &self,
        request: &super::LookupRequest,
        options: RequestOptions,
    ) -> Result<super::Chime> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/chimes/lookup",
                    operation: "chimes.lookup",
                    field: Some("chime"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Page through Chimes
    pub async fn page(&self, request: &super::PageRequest) -> Result<super::Page> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    /// Page through Chimes with per-request options.
    pub async fn page_with_options(
        &self,
        request: &super::PageRequest,
        options: RequestOptions,
    ) -> Result<super::Page> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/chimes/page",
                    operation: "chimes.page",
                    field: Some("page"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Retrieve effective, non-secret Chime delivery settings.
    pub async fn settings(&self) -> Result<super::Settings> {
        self.settings_with_options(RequestOptions::default()).await
    }
    /// Retrieve Chime delivery settings with per-request options.
    pub async fn settings_with_options(&self, options: RequestOptions) -> Result<super::Settings> {
        let body = serde_json::json!({});
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/chimes/settings",
                    operation: "chimes.settings",
                    field: Some("settings"),
                    authenticated: true,
                },
                Some(&body),
                options,
            )
            .await
    }

    /// Schedule Chimes
    pub async fn schedule(
        &self,
        request: &super::ScheduleRequest,
    ) -> Result<super::ScheduleCreationDetail> {
        self.schedule_with_options(request, RequestOptions::default())
            .await
    }
    /// Schedule Chimes with per-request options.
    pub async fn schedule_with_options(
        &self,
        request: &super::ScheduleRequest,
        options: RequestOptions,
    ) -> Result<super::ScheduleCreationDetail> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/chimes/schedule",
                    operation: "chimes.schedule",
                    field: Some("scheduled_chime"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Broadcast Chimes
    pub async fn broadcast(
        &self,
        request: &crate::broadcast::Request,
    ) -> Result<crate::broadcast::CreationDetail> {
        self.broadcast_with_options(request, RequestOptions::default())
            .await
    }
    /// Broadcast Chimes with per-request options.
    pub async fn broadcast_with_options(
        &self,
        request: &crate::broadcast::Request,
        options: RequestOptions,
    ) -> Result<crate::broadcast::CreationDetail> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/chimes/broadcast",
                    operation: "chimes.broadcast",
                    field: Some("broadcast"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }
}
