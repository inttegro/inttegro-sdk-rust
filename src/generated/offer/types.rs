//! Typed Commerce offer values.

use crate::{CustomData, CustomDataInput, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CouponBenefitParams {
    PercentOff { percent_off: CouponPercentOff },
    AmountOff { amount_off: CouponAmountOffParams },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CouponBenefit {
    PercentOff { percent_off: CouponPercentOff },
    AmountOff { amount_off: CouponAmountOff },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouponPercentOff {
    pub percentage: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouponAmountOffParams {
    pub amount: crate::money::AmountParams,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouponAmountOff {
    pub amount: crate::money::Amount,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouponDuration {
    pub value: i64,
    pub unit: CouponDurationUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CouponDurationUnit {
    Day,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouponPromoDefaults {
    pub duration: CouponDuration,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coupon {
    pub id: String,
    pub code: String,
    pub profile: Profile,
    pub active: bool,
    pub benefits: Vec<CouponBenefit>,
    pub promo_defaults: CouponPromoDefaults,
    pub created_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateCouponRequest {
    pub code: String,
    pub profile: Profile,
    pub benefits: Vec<CouponBenefitParams>,
    pub promo_defaults: CouponPromoDefaults,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomDataInput>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookupCouponRequest {
    pub coupon_id: String,
}

pub type CouponActionRequest = LookupCouponRequest;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateCouponRequest {
    pub coupon_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Profile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promo_defaults: Option<CouponPromoDefaults>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageCouponsRequest {
    pub page_number: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouponPage {
    pub number: i64,
    pub size: i64,
    pub coupons: Vec<Coupon>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DiscountConditionParams {
    MinimumOrderAmount {
        minimum_order_amount: DiscountMinimumOrderAmountParams,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DiscountCondition {
    MinimumOrderAmount {
        minimum_order_amount: DiscountMinimumOrderAmount,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountMinimumOrderAmountParams {
    pub amount: crate::money::AmountParams,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountMinimumOrderAmount {
    pub amount: crate::money::Amount,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DiscountAppliesTo {
    Order,
    LineItemType {
        line_item_type: DiscountLineItemType,
    },
    ProductType {
        product_type: DiscountProductType,
    },
    Product {
        product: DiscountIDs,
    },
    Bundle {
        bundle: DiscountIDs,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountLineItemType {
    pub r#type: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountProductType {
    pub r#type: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountIDs {
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DiscountBenefitParams {
    PercentOff {
        percent_off: DiscountPercentOffParams,
    },
    AmountOff {
        amount_off: DiscountAmountOffParams,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DiscountBenefit {
    PercentOff { percent_off: DiscountPercentOff },
    AmountOff { amount_off: DiscountAmountOff },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountPercentOffParams {
    pub percentage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_amount: Option<crate::money::AmountParams>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountPercentOff {
    pub percentage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_amount: Option<crate::money::Amount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscountAmountApplication {
    Once,
    PerUnit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountAmountOffParams {
    pub amount: crate::money::AmountParams,
    pub application: DiscountAmountApplication,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountAmountOff {
    pub amount: crate::money::Amount,
    pub application: DiscountAmountApplication,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Discount {
    pub id: String,
    pub profile: Profile,
    pub conditions: Vec<DiscountCondition>,
    pub applies_to: Vec<DiscountAppliesTo>,
    pub benefit: DiscountBenefit,
    pub active: bool,
    pub created_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateDiscountRequest {
    pub profile: Profile,
    pub conditions: Vec<DiscountConditionParams>,
    pub applies_to: Vec<DiscountAppliesTo>,
    pub benefit: DiscountBenefitParams,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomDataInput>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookupDiscountRequest {
    pub discount_id: String,
}

pub type DiscountActionRequest = LookupDiscountRequest;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssignDiscountCatalogTarget {
    pub r#type: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateDiscountRequest {
    pub discount_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Profile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assign_catalog_target: Option<AssignDiscountCatalogTarget>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageDiscountsRequest {
    pub page_number: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscountPage {
    pub number: i64,
    pub size: i64,
    pub discounts: Vec<Discount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromotionTargetType {
    Coupon,
    Discount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromotionStatus {
    Scheduled,
    Inactive,
    Active,
    Ended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromotionActivationMode {
    Automatic,
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromotionVisibility {
    Public,
    Private,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromotionSchedule {
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub visibility: PromotionVisibility,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromotionScheduleParams {
    pub starts_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<Timestamp>,
    pub visibility: PromotionVisibility,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromotionActivation {
    pub mode: PromotionActivationMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetReference {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromotionScheduleAdjustment {
    pub id: String,
    pub previous_ends_at: Timestamp,
    pub ends_at: Timestamp,
    pub direction: String,
    pub created_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Promotion {
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: PromotionTargetType,
    pub profile: Profile,
    pub schedule: PromotionSchedule,
    pub activation: PromotionActivation,
    pub priority: i64,
    pub status: PromotionStatus,
    pub created_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon: Option<TargetReference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<TargetReference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_activated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deactivated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_adjustments: Option<Vec<PromotionScheduleAdjustment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatePromotionRequest {
    #[serde(rename = "type")]
    pub r#type: PromotionTargetType,
    pub profile: Profile,
    pub schedule: PromotionScheduleParams,
    pub activation: PromotionActivation,
    pub priority: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon: Option<TargetReference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<TargetReference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomDataInput>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookupPromotionRequest {
    pub promo_id: String,
}

pub type PromotionActionRequest = LookupPromotionRequest;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdatePromotionRequest {
    pub promo_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Profile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<PromotionScheduleParams>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activation: Option<PromotionActivation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<CustomDataInput>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdjustPromotionScheduleRequest {
    pub promo_id: String,
    pub ends_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PagePromotionsRequest {
    pub page_number: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_targets: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_type: Option<PromotionTargetType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromotionPage {
    pub number: i64,
    pub size: i64,
    pub promos: Vec<Promotion>,
    pub coupons: Vec<Coupon>,
    pub discounts: Vec<Discount>,
}
