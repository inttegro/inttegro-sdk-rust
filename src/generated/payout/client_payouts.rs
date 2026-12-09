//! Typed Inttegro API resource operations.

#[allow(unused_imports)]
use crate::{
    BalanceSnapshot, Client, CountrySpecifications, CreateFileRequest, FileDownload,
    FulfillUploadRequest, OpenFileLinkRequest, RequestOptions, RequestSpec, Result,
};
/// Operations for Inttegro payouts.
#[derive(Clone)]
pub struct Payouts {
    client: Client,
}

impl Payouts {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Schedule a payout
    pub async fn schedule(&self, request: &super::ScheduleRequest) -> Result<super::Payout> {
        self.schedule_with_options(request, RequestOptions::default())
            .await
    }
    /// Schedule a payout with per-request options.
    pub async fn schedule_with_options(
        &self,
        request: &super::ScheduleRequest,
        options: RequestOptions,
    ) -> Result<super::Payout> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/schedule",
                    operation: "payouts.schedule",
                    field: Some("payout"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Lookup a payout
    pub async fn lookup(&self, request: &super::LookupRequest) -> Result<super::Payout> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    /// Lookup a payout with per-request options.
    pub async fn lookup_with_options(
        &self,
        request: &super::LookupRequest,
        options: RequestOptions,
    ) -> Result<super::Payout> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/lookup",
                    operation: "payouts.lookup",
                    field: Some("payout"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Set payout destinations
    pub async fn set_destinations(
        &self,
        request: &super::SetDestinationsRequest,
    ) -> Result<super::SettingsMutation> {
        self.set_destinations_with_options(request, RequestOptions::default())
            .await
    }
    /// Set payout destinations with per-request options.
    pub async fn set_destinations_with_options(
        &self,
        request: &super::SetDestinationsRequest,
        options: RequestOptions,
    ) -> Result<super::SettingsMutation> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/set_destinations",
                    operation: "payouts.set_destinations",
                    field: Some("settings"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Updates the inclusive payout amount range for GHS.
    ///
    /// Amounts are integral minor units, so `25000` represents GHS 250.00. The
    /// minimum must not exceed the maximum, and both values must be permitted by
    /// the application's operating policy. Returns the effective payout settings.
    pub async fn set_limits(
        &self,
        request: &super::SetLimitsRequest,
    ) -> Result<super::SettingsMutation> {
        self.set_limits_with_options(request, RequestOptions::default())
            .await
    }
    /// Updates payout limits with explicit request options.
    pub async fn set_limits_with_options(
        &self,
        request: &super::SetLimitsRequest,
        options: RequestOptions,
    ) -> Result<super::SettingsMutation> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/set_limits",
                    operation: "payouts.set_limits",
                    field: Some("settings"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Selects when balance transactions become eligible for future payouts.
    ///
    /// The selected canonical rule must be permitted by the application's
    /// operating policy. Changing it does not rewrite payouts that have already
    /// been created. Returns the effective payout settings.
    pub async fn set_bt_aging_spec(
        &self,
        request: &super::SetBTAgingSpecRequest,
    ) -> Result<super::SettingsMutation> {
        self.set_bt_aging_spec_with_options(request, RequestOptions::default())
            .await
    }
    /// Selects the aging rule with explicit request options.
    pub async fn set_bt_aging_spec_with_options(
        &self,
        request: &super::SetBTAgingSpecRequest,
        options: RequestOptions,
    ) -> Result<super::SettingsMutation> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/set_bt_aging_spec",
                    operation: "payouts.set_bt_aging_spec",
                    field: Some("settings"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Get payout settings
    pub async fn settings(&self) -> Result<super::SettingsLookup> {
        self.settings_with_options(RequestOptions::default()).await
    }
    /// Get payout settings with per-request options.
    pub async fn settings_with_options(
        &self,
        options: RequestOptions,
    ) -> Result<super::SettingsLookup> {
        let body = serde_json::json!({});
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/settings",
                    operation: "payouts.settings",
                    field: Some("settings"),
                    authenticated: true,
                },
                Some(&body),
                options,
            )
            .await
    }

    /// Disable automatic payouts
    pub async fn disable(&self) -> Result<super::SettingsMutation> {
        self.disable_with_options(RequestOptions::default()).await
    }
    /// Disable automatic payouts with per-request options.
    pub async fn disable_with_options(
        &self,
        options: RequestOptions,
    ) -> Result<super::SettingsMutation> {
        let body = serde_json::json!({});
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/disable",
                    operation: "payouts.disable",
                    field: Some("settings"),
                    authenticated: true,
                },
                Some(&body),
                options,
            )
            .await
    }

    /// Enable automatic payouts
    pub async fn enable(&self) -> Result<super::SettingsMutation> {
        self.enable_with_options(RequestOptions::default()).await
    }
    /// Enable automatic payouts with per-request options.
    pub async fn enable_with_options(
        &self,
        options: RequestOptions,
    ) -> Result<super::SettingsMutation> {
        let body = serde_json::json!({});
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/enable",
                    operation: "payouts.enable",
                    field: Some("settings"),
                    authenticated: true,
                },
                Some(&body),
                options,
            )
            .await
    }

    /// Page through payouts
    pub async fn page(&self, request: &super::PageRequest) -> Result<super::Page> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    /// Page through payouts with per-request options.
    pub async fn page_with_options(
        &self,
        request: &super::PageRequest,
        options: RequestOptions,
    ) -> Result<super::Page> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/page",
                    operation: "payouts.page",
                    field: Some("page"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Search payouts.
    pub async fn search(&self, request: &crate::search::Request) -> Result<crate::search::Page> {
        self.search_with_options(request, RequestOptions::default())
            .await
    }

    pub async fn search_with_options(
        &self,
        request: &crate::search::Request,
        options: RequestOptions,
    ) -> Result<crate::search::Page> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/search",
                    operation: "payouts.search",
                    field: Some("search"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }

    /// Cancel a scheduled payout
    pub async fn cancel(&self, request: &super::CancelRequest) -> Result<super::Payout> {
        self.cancel_with_options(request, RequestOptions::default())
            .await
    }
    /// Cancel a scheduled payout with per-request options.
    pub async fn cancel_with_options(
        &self,
        request: &super::CancelRequest,
        options: RequestOptions,
    ) -> Result<super::Payout> {
        self.client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: "/payouts/cancel",
                    operation: "payouts.cancel",
                    field: Some("payout"),
                    authenticated: true,
                },
                Some(request),
                options,
            )
            .await
    }
}
