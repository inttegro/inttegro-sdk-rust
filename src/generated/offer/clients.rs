//! Typed coupon, discount, and promotion operations.

use super::*;
use crate::{Client, RequestOptions, RequestSpec, Result};

macro_rules! resource_call {
    ($self:ident, $request:ident, $options:ident, $path:literal, $operation:literal, $field:literal, $output:ty) => {
        $self
            .client
            .request_resource(
                RequestSpec {
                    method: "POST",
                    path: $path,
                    operation: $operation,
                    field: Some($field),
                    authenticated: true,
                },
                Some($request),
                $options,
            )
            .await
    };
}

#[derive(Clone)]
pub struct Coupons {
    client: Client,
}
impl Coupons {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
    pub async fn create(&self, request: &CreateCouponRequest) -> Result<Coupon> {
        self.create_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn create_with_options(
        &self,
        request: &CreateCouponRequest,
        options: RequestOptions,
    ) -> Result<Coupon> {
        resource_call!(
            self,
            request,
            options,
            "/coupons/create",
            "coupons.create",
            "coupon",
            Coupon
        )
    }
    pub async fn lookup(&self, request: &LookupCouponRequest) -> Result<Coupon> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn lookup_with_options(
        &self,
        request: &LookupCouponRequest,
        options: RequestOptions,
    ) -> Result<Coupon> {
        resource_call!(
            self,
            request,
            options,
            "/coupons/lookup",
            "coupons.lookup",
            "coupon",
            Coupon
        )
    }
    pub async fn update(&self, request: &UpdateCouponRequest) -> Result<Coupon> {
        self.update_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn update_with_options(
        &self,
        request: &UpdateCouponRequest,
        options: RequestOptions,
    ) -> Result<Coupon> {
        resource_call!(
            self,
            request,
            options,
            "/coupons/update",
            "coupons.update",
            "coupon",
            Coupon
        )
    }
    pub async fn page(&self, request: &PageCouponsRequest) -> Result<CouponPage> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn page_with_options(
        &self,
        request: &PageCouponsRequest,
        options: RequestOptions,
    ) -> Result<CouponPage> {
        resource_call!(
            self,
            request,
            options,
            "/coupons/page",
            "coupons.page",
            "page",
            CouponPage
        )
    }
    pub async fn archive(&self, request: &CouponActionRequest) -> Result<Coupon> {
        self.archive_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn archive_with_options(
        &self,
        request: &CouponActionRequest,
        options: RequestOptions,
    ) -> Result<Coupon> {
        resource_call!(
            self,
            request,
            options,
            "/coupons/archive",
            "coupons.archive",
            "coupon",
            Coupon
        )
    }
}

#[derive(Clone)]
pub struct Discounts {
    client: Client,
}
impl Discounts {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
    pub async fn create(&self, request: &CreateDiscountRequest) -> Result<Discount> {
        self.create_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn create_with_options(
        &self,
        request: &CreateDiscountRequest,
        options: RequestOptions,
    ) -> Result<Discount> {
        resource_call!(
            self,
            request,
            options,
            "/discounts/create",
            "discounts.create",
            "discount",
            Discount
        )
    }
    pub async fn lookup(&self, request: &LookupDiscountRequest) -> Result<Discount> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn lookup_with_options(
        &self,
        request: &LookupDiscountRequest,
        options: RequestOptions,
    ) -> Result<Discount> {
        resource_call!(
            self,
            request,
            options,
            "/discounts/lookup",
            "discounts.lookup",
            "discount",
            Discount
        )
    }
    pub async fn update(&self, request: &UpdateDiscountRequest) -> Result<Discount> {
        self.update_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn update_with_options(
        &self,
        request: &UpdateDiscountRequest,
        options: RequestOptions,
    ) -> Result<Discount> {
        resource_call!(
            self,
            request,
            options,
            "/discounts/update",
            "discounts.update",
            "discount",
            Discount
        )
    }
    pub async fn page(&self, request: &PageDiscountsRequest) -> Result<DiscountPage> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn page_with_options(
        &self,
        request: &PageDiscountsRequest,
        options: RequestOptions,
    ) -> Result<DiscountPage> {
        resource_call!(
            self,
            request,
            options,
            "/discounts/page",
            "discounts.page",
            "page",
            DiscountPage
        )
    }
    pub async fn archive(&self, request: &DiscountActionRequest) -> Result<Discount> {
        self.archive_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn archive_with_options(
        &self,
        request: &DiscountActionRequest,
        options: RequestOptions,
    ) -> Result<Discount> {
        resource_call!(
            self,
            request,
            options,
            "/discounts/archive",
            "discounts.archive",
            "discount",
            Discount
        )
    }
}

#[derive(Clone)]
pub struct Promotions {
    client: Client,
}
impl Promotions {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
    pub async fn create(&self, request: &CreatePromotionRequest) -> Result<Promotion> {
        self.create_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn create_with_options(
        &self,
        request: &CreatePromotionRequest,
        options: RequestOptions,
    ) -> Result<Promotion> {
        resource_call!(
            self,
            request,
            options,
            "/promos/create",
            "promos.create",
            "promo",
            Promotion
        )
    }
    pub async fn lookup(&self, request: &LookupPromotionRequest) -> Result<Promotion> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn lookup_with_options(
        &self,
        request: &LookupPromotionRequest,
        options: RequestOptions,
    ) -> Result<Promotion> {
        resource_call!(
            self,
            request,
            options,
            "/promos/lookup",
            "promos.lookup",
            "promo",
            Promotion
        )
    }
    pub async fn update(&self, request: &UpdatePromotionRequest) -> Result<Promotion> {
        self.update_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn update_with_options(
        &self,
        request: &UpdatePromotionRequest,
        options: RequestOptions,
    ) -> Result<Promotion> {
        resource_call!(
            self,
            request,
            options,
            "/promos/update",
            "promos.update",
            "promo",
            Promotion
        )
    }
    pub async fn page(&self, request: &PagePromotionsRequest) -> Result<PromotionPage> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn page_with_options(
        &self,
        request: &PagePromotionsRequest,
        options: RequestOptions,
    ) -> Result<PromotionPage> {
        resource_call!(
            self,
            request,
            options,
            "/promos/page",
            "promos.page",
            "page",
            PromotionPage
        )
    }
    pub async fn activate(&self, request: &PromotionActionRequest) -> Result<Promotion> {
        self.activate_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn activate_with_options(
        &self,
        request: &PromotionActionRequest,
        options: RequestOptions,
    ) -> Result<Promotion> {
        resource_call!(
            self,
            request,
            options,
            "/promos/activate",
            "promos.activate",
            "promo",
            Promotion
        )
    }
    pub async fn deactivate(&self, request: &PromotionActionRequest) -> Result<Promotion> {
        self.deactivate_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn deactivate_with_options(
        &self,
        request: &PromotionActionRequest,
        options: RequestOptions,
    ) -> Result<Promotion> {
        resource_call!(
            self,
            request,
            options,
            "/promos/deactivate",
            "promos.deactivate",
            "promo",
            Promotion
        )
    }
    pub async fn adjust_schedule(
        &self,
        request: &AdjustPromotionScheduleRequest,
    ) -> Result<Promotion> {
        self.adjust_schedule_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn adjust_schedule_with_options(
        &self,
        request: &AdjustPromotionScheduleRequest,
        options: RequestOptions,
    ) -> Result<Promotion> {
        resource_call!(
            self,
            request,
            options,
            "/promos/adjust_schedule",
            "promos.adjust_schedule",
            "promo",
            Promotion
        )
    }
    pub async fn archive(&self, request: &PromotionActionRequest) -> Result<Promotion> {
        self.archive_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn archive_with_options(
        &self,
        request: &PromotionActionRequest,
        options: RequestOptions,
    ) -> Result<Promotion> {
        resource_call!(
            self,
            request,
            options,
            "/promos/archive",
            "promos.archive",
            "promo",
            Promotion
        )
    }
}
