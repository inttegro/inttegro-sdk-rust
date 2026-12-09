# Changelog

## 0.15.0

- Breaking: dropped redundant generated type prefixes across request and domain models.
- Breaking: aligned balance-transaction models to the public contract, including payment amount partitions.

## 0.14.0

- Added typed coupon, discount, and promotion resources covering their complete
  public operation sets.

## 0.13.0

- Added strongly typed payout settings operations for configuring GHS amount
  limits and selecting the balance-transaction aging specification.

## 0.12.0

- Breaking: removed provider-specific Chime delivery-event fields and the
  internal email-event ingestion model from the public SDK.
- Replaced known map-shaped response data with typed application capability and
  document-delivery models.
- Removed the nominal `price` response field where the API does not return it.
- Added typed lookup of effective, non-secret Chime delivery settings.

## 0.11.0

- Breaking: renamed the children-policy and operating-policy balance-transaction
  aging identifier from `public_id` to `id` to match the public API contract.
- Added active children-policy projections to typed application create, lookup,
  and update responses.
- Added immutable version lookup and page history for children and operating
  policies.
- Added typed payout balance-transaction allocation statuses.

## 0.10.0

- Added typed private-beta children-policy lookup and operating-policy create,
  lookup, and versioned update endpoints.
- Added typed operating-policy selection to application create and update,
  together with gated operating-policy projections on application responses.

## 0.9.0

- Breaking: replaced the legacy flat payout minimum with typed
  `limits.amount.min` and `limits.amount.max` values.
- Breaking: reshaped application placement relationships around a typed parent
  identity.
- Added typed payment and payout capability lookup for the authenticated app.
- Added payment receipt data separately from invoice data.

## 0.8.0

- Breaking: replaced the payout status `invalid` with `failed`.
- Added typed payout failure details with a stable reason, caller-safe detail,
  retry guidance, and a separate lifecycle timestamp.
- Added the application-scoped financial-account fingerprint to typed
  responses.

## 0.7.0

- Added typed hosted Buy-page text overrides to Purchase Intent create,
  update, and response models, including explicit default restoration.

## 0.6.2

- Restored the broad Inttegro API description while retaining searchable
  crates.io metadata.

## 0.6.1

- Added searchable crates.io metadata and clearer GHS checkout and Ghana
  Mobile Money positioning for developers evaluating the SDK.

## 0.6.0

- Added the required application-scoped customer fingerprint to typed customer
  responses for possible duplicate-record detection.

## 0.5.0

- Breaking: replaced payout `balance_transactions` ID strings with typed
  contribution models containing the source transaction's original amount and
  the exact amount allocated to the payout.
- Added complete payment balance-transaction allocation history together with
  available, pending, and spent amount partitions.

## 0.4.0

- Added typed search across customers, financial accounts, orders, payouts, and
  products, including filters, facets, sorting, cursor pagination, totals, and
  freshness metadata.
- Added typed verification purposes for OTP initiation requests.

## 0.3.0

- Breaking: replaced payout maps and generic payloads with named request,
  response, settings, page, error, and destination models.
- Made `ghs` the explicit supported payout-destination field and kept payout
  timestamps behind the strongly typed `Timestamp` value.
- Added fluent resource semantics and removed server-internal purchase-intent
  activity response models.

## 0.2.0

- Breaking: replaced generic maps with named models for balances, purchase intents, products, payment methods, payments, and orders.
- Breaking: exposed API timestamps through the strongly typed `Timestamp` value.

## 0.1.1

- Tightened financial-account and payment-method response models to exclude internal platform fields.

## 0.1.0

- Initial typed server SDK.
