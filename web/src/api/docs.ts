import { isProductCategory } from "./fronts";
import {
  isArrayOf,
  isBoolean,
  isNumber,
  isRecord,
  isString,
  requestBytes,
  requestJson,
  requestText,
} from "./http";
import { isFrontCategory } from "./status";
import type {
  ContractName,
  EndpointDoc,
  FrontDoc,
  ProductCodeDoc,
  ProductDoc,
  ProductFieldDoc,
} from "./types";

export const ALL_CONTRACTS: ReadonlyArray<{
  name: ContractName;
  label: string;
  filename: string;
  binary: boolean;
}> = [
  { name: "grpc.proto", label: "gRPC 服务协议定义", filename: "x_upt.proto", binary: false },
  { name: "grpc.fds", label: "gRPC 二进制描述符集", filename: "x_upt.fds", binary: true },
  { name: "soap.wsdl", label: "SOAP 1.1 服务描述", filename: "x_upt.wsdl", binary: false },
  { name: "graphql.sdl", label: "GraphQL 模式定义", filename: "schema.graphql", binary: false },
  {
    name: "upstream-openapi.json",
    label: "模拟上游接口 OpenAPI",
    filename: "upstream-openapi.json",
    binary: false,
  },
  {
    name: "admin-openapi.json",
    label: "管理控制台 OpenAPI",
    filename: "admin-openapi.json",
    binary: false,
  },
];

export function isEndpointDoc(value: unknown): value is EndpointDoc {
  return (
    isRecord(value) &&
    isString(value.method) &&
    isString(value.path) &&
    isString(value.description) &&
    isString(value.request_example) &&
    isString(value.response_example) &&
    isString(value.curl_example)
  );
}

export function isFrontDoc(value: unknown): value is FrontDoc {
  return (
    isRecord(value) &&
    isString(value.name) &&
    isFrontCategory(value.category) &&
    isString(value.protocol) &&
    isString(value.host) &&
    isNumber(value.port) &&
    isBoolean(value.enabled) &&
    isString(value.summary) &&
    isString(value.auth_notes) &&
    isArrayOf(value.endpoints, isEndpointDoc)
  );
}

function isFrontDocsResponse(value: unknown): value is { items: FrontDoc[] } {
  return isRecord(value) && isArrayOf(value.items, isFrontDoc);
}

export function fetchFrontDocs(): Promise<{ items: FrontDoc[] }> {
  return requestJson("/api/v1/docs/fronts", isFrontDocsResponse);
}

function isProductFieldDoc(value: unknown): value is ProductFieldDoc {
  return (
    isRecord(value) &&
    isString(value.name) &&
    isBoolean(value.required) &&
    isString(value.field_type) &&
    isString(value.description)
  );
}

function isProductCodeDoc(value: unknown): value is ProductCodeDoc {
  return (
    isRecord(value) && isString(value.code) && isString(value.description)
  );
}

export function isProductDoc(value: unknown): value is ProductDoc {
  return (
    isRecord(value) &&
    isString(value.product_id) &&
    isString(value.name) &&
    isProductCategory(value.category) &&
    isString(value.category_label) &&
    isBoolean(value.enabled) &&
    isNumber(value.sample_count) &&
    isBoolean(value.is_async) &&
    isString(value.method) &&
    isString(value.path) &&
    isString(value.summary) &&
    isString(value.token_endpoint) &&
    isString(value.call_endpoint) &&
    isArrayOf(value.request_fields, isProductFieldDoc) &&
    isArrayOf(value.response_fields, isProductFieldDoc) &&
    isArrayOf(value.status_codes, isProductCodeDoc) &&
    isString(value.request_example) &&
    isString(value.response_example) &&
    isString(value.curl_example)
  );
}

function isProductDocsResponse(value: unknown): value is { items: ProductDoc[] } {
  return isRecord(value) && isArrayOf(value.items, isProductDoc);
}

export function fetchProductDocs(): Promise<{ items: ProductDoc[] }> {
  return requestJson("/api/v1/docs/products", isProductDocsResponse);
}

export function contractDownloadUrl(name: ContractName): string {
  return `/api/v1/contracts/${encodeURIComponent(name)}?download=1`;
}

export function fetchContractText(name: ContractName): Promise<string> {
  return requestText(`/api/v1/contracts/${encodeURIComponent(name)}`);
}

export function fetchContractBytes(name: ContractName): Promise<Uint8Array> {
  return requestBytes(`/api/v1/contracts/${encodeURIComponent(name)}`);
}
