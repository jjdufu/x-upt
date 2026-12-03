import {
  isArrayOf,
  isBoolean,
  isNumber,
  isRecord,
  isString,
  requestJson,
} from "./http";
import { isFrontStatus, isLatencyPolicy, isMethodStatus } from "./status";
import type {
  BusinessMethodId,
  FrontStatus,
  FrontUpdatePayload,
  LatencyPolicy,
  MethodStatus,
  ProductBatchUpdatePayload,
  ProductCategory,
  ProductSample,
  ProductSampleCreatePayload,
  ProductStatus,
  ProductUpdatePayload,
} from "./types";

export function isProductCategory(value: unknown): value is ProductCategory {
  return (
    value === "vehicle_info" ||
    value === "insurance_fraud" ||
    value === "identity_face" ||
    value === "location_transport" ||
    value === "enterprise_credit" ||
    value === "async_report"
  );
}

export function isProductStatus(value: unknown): value is ProductStatus {
  return (
    isRecord(value) &&
    isString(value.product_id) &&
    isString(value.name) &&
    isProductCategory(value.category) &&
    isString(value.category_label) &&
    isString(value.path) &&
    isBoolean(value.is_async) &&
    isNumber(value.success_code) &&
    isBoolean(value.enabled) &&
    isLatencyPolicy(value.latency) &&
    isNumber(value.sample_count)
  );
}

function isFrontListResponse(value: unknown): value is { items: FrontStatus[] } {
  return isRecord(value) && isArrayOf(value.items, isFrontStatus);
}

function isProductListResponse(value: unknown): value is { items: ProductStatus[] } {
  return isRecord(value) && isArrayOf(value.items, isProductStatus);
}

export function enableMethod(method: BusinessMethodId): Promise<MethodStatus> {
  return requestJson(
    `/api/v1/methods/${encodeURIComponent(method)}/enable`,
    isMethodStatus,
    { method: "POST" },
  );
}

export function disableMethod(method: BusinessMethodId): Promise<MethodStatus> {
  return requestJson(
    `/api/v1/methods/${encodeURIComponent(method)}/disable`,
    isMethodStatus,
    { method: "POST" },
  );
}

export function updateMethodLatency(
  method: BusinessMethodId,
  latency: LatencyPolicy,
): Promise<MethodStatus> {
  return requestJson(
    `/api/v1/methods/${encodeURIComponent(method)}/latency`,
    isMethodStatus,
    { method: "PUT", body: latency },
  );
}

export function fetchEnvelopeProducts(): Promise<{ items: ProductStatus[] }> {
  return requestJson("/api/v1/envelope-products", isProductListResponse);
}

export function updateEnvelopeProduct(
  productId: string,
  payload: ProductUpdatePayload,
): Promise<ProductStatus> {
  return requestJson(
    `/api/v1/envelope-products/${encodeURIComponent(productId)}`,
    isProductStatus,
    { method: "PUT", body: payload },
  );
}

export function isProductSample(value: unknown): value is ProductSample {
  return (
    isRecord(value) &&
    isString(value.sample_id) &&
    isString(value.source) &&
    isNumber(value.result_code) &&
    "result_body" in value
  );
}

function isProductSampleListResponse(
  value: unknown,
): value is { items: ProductSample[] } {
  return isRecord(value) && isArrayOf(value.items, isProductSample);
}

export function batchUpdateEnvelopeProducts(
  payload: ProductBatchUpdatePayload,
): Promise<{ items: ProductStatus[] }> {
  return requestJson("/api/v1/envelope-products/batch", isProductListResponse, {
    method: "PUT",
    body: payload,
  });
}

export function fetchProductSamples(
  productId: string,
): Promise<{ items: ProductSample[] }> {
  return requestJson(
    `/api/v1/envelope-products/${encodeURIComponent(productId)}/samples`,
    isProductSampleListResponse,
  );
}

export function createProductSample(
  productId: string,
  payload: ProductSampleCreatePayload,
): Promise<ProductSample> {
  return requestJson(
    `/api/v1/envelope-products/${encodeURIComponent(productId)}/samples`,
    isProductSample,
    { method: "POST", body: payload },
  );
}

export function deleteProductSample(
  productId: string,
  sampleId: string,
): Promise<ProductStatus> {
  return requestJson(
    `/api/v1/envelope-products/${encodeURIComponent(productId)}/samples/${encodeURIComponent(sampleId)}`,
    isProductStatus,
    { method: "DELETE" },
  );
}

export function resetProductSamples(productId: string): Promise<ProductStatus> {
  return requestJson(
    `/api/v1/envelope-products/${encodeURIComponent(productId)}/samples/reset`,
    isProductStatus,
    { method: "POST" },
  );
}

export function fetchFronts(): Promise<{ items: FrontStatus[] }> {
  return requestJson("/api/v1/fronts", isFrontListResponse);
}

export function updateFront(
  front: string,
  payload: FrontUpdatePayload,
): Promise<FrontStatus> {
  return requestJson(
    `/api/v1/fronts/${encodeURIComponent(front)}`,
    isFrontStatus,
    { method: "PUT", body: payload },
  );
}

export function enableFront(front: string): Promise<FrontStatus> {
  return requestJson(
    `/api/v1/fronts/${encodeURIComponent(front)}/enable`,
    isFrontStatus,
    { method: "POST" },
  );
}

export function disableFront(front: string): Promise<FrontStatus> {
  return requestJson(
    `/api/v1/fronts/${encodeURIComponent(front)}/disable`,
    isFrontStatus,
    { method: "POST" },
  );
}
