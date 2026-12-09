//! Generated, typed Inttegro domain or request value. Do not edit manually.

use crate::CustomData;
use serde::{Deserialize, Serialize};

/// Typed Inttegro request parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateExistingCustomerInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_method_data: Option<crate::payment_method::DataInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement_descriptor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement_descriptor_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execute_payment: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finalize: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_meta: Option<super::CreateExistingCustomerInputRequestMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkout_settings: Option<super::CreateExistingCustomerInputCheckoutSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_settings: Option<crate::checkout::InvoiceSettingsInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payout_settings: Option<super::PayoutSettingsRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_details: Option<crate::checkout::BillingDetailsInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping: Option<super::ShippingInput>,
    pub customer_id: String,
    pub line_items: Vec<super::LineItemInput>,
}
