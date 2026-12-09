//! Typed coupon, discount, and promotion operations.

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
    pub async fn create(&self, request: &super::CreateCouponRequest) -> Result<super::Coupon> {
        self.create_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn create_with_options(
        &self,
        request: &super::CreateCouponRequest,
        options: RequestOptions,
    ) -> Result<super::Coupon> {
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
    pub async fn lookup(&self, request: &super::LookupCouponRequest) -> Result<super::Coupon> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn lookup_with_options(
        &self,
        request: &super::LookupCouponRequest,
        options: RequestOptions,
    ) -> Result<super::Coupon> {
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
    pub async fn update(&self, request: &super::UpdateCouponRequest) -> Result<super::Coupon> {
        self.update_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn update_with_options(
        &self,
        request: &super::UpdateCouponRequest,
        options: RequestOptions,
    ) -> Result<super::Coupon> {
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
    pub async fn page(&self, request: &super::PageCouponsRequest) -> Result<super::CouponPage> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn page_with_options(
        &self,
        request: &super::PageCouponsRequest,
        options: RequestOptions,
    ) -> Result<super::CouponPage> {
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
    pub async fn archive(&self, request: &super::CouponActionRequest) -> Result<super::Coupon> {
        self.archive_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn archive_with_options(
        &self,
        request: &super::CouponActionRequest,
        options: RequestOptions,
    ) -> Result<super::Coupon> {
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
    pub async fn create(&self, request: &super::CreateDiscountRequest) -> Result<super::Discount> {
        self.create_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn create_with_options(
        &self,
        request: &super::CreateDiscountRequest,
        options: RequestOptions,
    ) -> Result<super::Discount> {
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
    pub async fn lookup(&self, request: &super::LookupDiscountRequest) -> Result<super::Discount> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn lookup_with_options(
        &self,
        request: &super::LookupDiscountRequest,
        options: RequestOptions,
    ) -> Result<super::Discount> {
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
    pub async fn update(&self, request: &super::UpdateDiscountRequest) -> Result<super::Discount> {
        self.update_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn update_with_options(
        &self,
        request: &super::UpdateDiscountRequest,
        options: RequestOptions,
    ) -> Result<super::Discount> {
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
    pub async fn page(&self, request: &super::PageDiscountsRequest) -> Result<super::DiscountPage> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn page_with_options(
        &self,
        request: &super::PageDiscountsRequest,
        options: RequestOptions,
    ) -> Result<super::DiscountPage> {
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
    pub async fn archive(&self, request: &super::DiscountActionRequest) -> Result<super::Discount> {
        self.archive_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn archive_with_options(
        &self,
        request: &super::DiscountActionRequest,
        options: RequestOptions,
    ) -> Result<super::Discount> {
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
    pub async fn create(
        &self,
        request: &super::CreatePromotionRequest,
    ) -> Result<super::Promotion> {
        self.create_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn create_with_options(
        &self,
        request: &super::CreatePromotionRequest,
        options: RequestOptions,
    ) -> Result<super::Promotion> {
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
    pub async fn lookup(
        &self,
        request: &super::LookupPromotionRequest,
    ) -> Result<super::Promotion> {
        self.lookup_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn lookup_with_options(
        &self,
        request: &super::LookupPromotionRequest,
        options: RequestOptions,
    ) -> Result<super::Promotion> {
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
    pub async fn update(
        &self,
        request: &super::UpdatePromotionRequest,
    ) -> Result<super::Promotion> {
        self.update_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn update_with_options(
        &self,
        request: &super::UpdatePromotionRequest,
        options: RequestOptions,
    ) -> Result<super::Promotion> {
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
    pub async fn page(
        &self,
        request: &super::PagePromotionsRequest,
    ) -> Result<super::PromotionPage> {
        self.page_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn page_with_options(
        &self,
        request: &super::PagePromotionsRequest,
        options: RequestOptions,
    ) -> Result<super::PromotionPage> {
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
    pub async fn activate(
        &self,
        request: &super::PromotionActionRequest,
    ) -> Result<super::Promotion> {
        self.activate_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn activate_with_options(
        &self,
        request: &super::PromotionActionRequest,
        options: RequestOptions,
    ) -> Result<super::Promotion> {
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
    pub async fn deactivate(
        &self,
        request: &super::PromotionActionRequest,
    ) -> Result<super::Promotion> {
        self.deactivate_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn deactivate_with_options(
        &self,
        request: &super::PromotionActionRequest,
        options: RequestOptions,
    ) -> Result<super::Promotion> {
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
        request: &super::AdjustPromotionScheduleRequest,
    ) -> Result<super::Promotion> {
        self.adjust_schedule_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn adjust_schedule_with_options(
        &self,
        request: &super::AdjustPromotionScheduleRequest,
        options: RequestOptions,
    ) -> Result<super::Promotion> {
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
    pub async fn archive(
        &self,
        request: &super::PromotionActionRequest,
    ) -> Result<super::Promotion> {
        self.archive_with_options(request, RequestOptions::default())
            .await
    }
    pub async fn archive_with_options(
        &self,
        request: &super::PromotionActionRequest,
        options: RequestOptions,
    ) -> Result<super::Promotion> {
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
