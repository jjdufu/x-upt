<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";

import { fetchFrontDocs, fetchProductDocs } from "../api/docs";
import { ApiRequestError } from "../api/http";
import type { FrontDoc, ProductDoc } from "../api/types";
import UiBadge from "../components/ui/UiBadge.vue";
import UiButton from "../components/ui/UiButton.vue";
import UiCard from "../components/ui/UiCard.vue";
import UiCodeBlock from "../components/ui/UiCodeBlock.vue";
import UiInput from "../components/ui/UiInput.vue";
import { useToast } from "../composables/useToast";

type DocGroupKey =
  | "vehicle_info"
  | "insurance_fraud"
  | "identity_face"
  | "location_transport"
  | "enterprise_credit"
  | "async_report"
  | "front_core"
  | "front_envelope";

interface DocGroupMeta {
  key: DocGroupKey;
  label: string;
  sectionTag: string;
  dotClass: string;
  badgeClass: string;
}

type IndexedDocItem =
  | {
      key: string;
      kind: "product";
      index: number;
      indexLabel: string;
      groupKey: DocGroupKey;
      title: string;
      subtitle: string;
      enabled: boolean;
      product: ProductDoc;
    }
  | {
      key: string;
      kind: "front";
      index: number;
      indexLabel: string;
      groupKey: DocGroupKey;
      title: string;
      subtitle: string;
      enabled: boolean;
      front: FrontDoc;
    };

interface IndexedDocGroup {
  meta: DocGroupMeta;
  items: IndexedDocItem[];
}

const DOC_GROUPS: ReadonlyArray<DocGroupMeta> = [
  {
    key: "vehicle_info",
    label: "车辆基础与估值",
    sectionTag: "信封产品",
    dotClass: "bg-sky-500",
    badgeClass: "border-sky-200 bg-sky-50 text-sky-700",
  },
  {
    key: "insurance_fraud",
    label: "车险核保与反欺诈",
    sectionTag: "信封产品",
    dotClass: "bg-indigo-500",
    badgeClass: "border-indigo-200 bg-indigo-50 text-indigo-700",
  },
  {
    key: "identity_face",
    label: "身份与人像核验",
    sectionTag: "信封产品",
    dotClass: "bg-emerald-500",
    badgeClass: "border-emerald-200 bg-emerald-50 text-emerald-700",
  },
  {
    key: "location_transport",
    label: "定位轨迹与运政",
    sectionTag: "信封产品",
    dotClass: "bg-amber-500",
    badgeClass: "border-amber-200 bg-amber-50 text-amber-700",
  },
  {
    key: "enterprise_credit",
    label: "企业工商与征信",
    sectionTag: "信封产品",
    dotClass: "bg-violet-500",
    badgeClass: "border-violet-200 bg-violet-50 text-violet-700",
  },
  {
    key: "async_report",
    label: "异步报告与下载",
    sectionTag: "信封产品",
    dotClass: "bg-rose-500",
    badgeClass: "border-rose-200 bg-rose-50 text-rose-700",
  },
  {
    key: "front_core",
    label: "核心业务接入面",
    sectionTag: "协议接入",
    dotClass: "bg-slate-700",
    badgeClass: "border-slate-300 bg-slate-100 text-slate-700",
  },
  {
    key: "front_envelope",
    label: "信封协议接入面",
    sectionTag: "协议接入",
    dotClass: "bg-teal-600",
    badgeClass: "border-teal-200 bg-teal-50 text-teal-700",
  },
];

const PRODUCT_CATEGORY_KEYS = new Set<DocGroupKey>([
  "vehicle_info",
  "insurance_fraud",
  "identity_face",
  "location_transport",
  "enterprise_credit",
  "async_report",
]);

const { push } = useToast();

const loading = ref(false);
const keyword = ref("");
const mobileIndexOpen = ref(true);

const frontDocs = ref<FrontDoc[]>([]);
const productDocs = ref<ProductDoc[]>([]);
const selectedKey = ref("");

const expandedGroups = reactive<Record<DocGroupKey, boolean>>({
  vehicle_info: true,
  insurance_fraud: true,
  identity_face: true,
  location_transport: true,
  enterprise_credit: true,
  async_report: true,
  front_core: true,
  front_envelope: true,
});

function formatIndex(num: number): string {
  return String(num).padStart(2, "0");
}

function normalizeProductGroup(category: string): DocGroupKey {
  if (PRODUCT_CATEGORY_KEYS.has(category as DocGroupKey)) {
    return category as DocGroupKey;
  }
  return "vehicle_info";
}

function normalizeFrontGroup(category: string): DocGroupKey {
  return category === "envelope" ? "front_envelope" : "front_core";
}

const allIndexedItems = computed<IndexedDocItem[]>(() => {
  const groupedBuckets = new Map<DocGroupKey, Array<ProductDoc | FrontDoc>>();
  for (const meta of DOC_GROUPS) {
    groupedBuckets.set(meta.key, []);
  }
  for (const p of productDocs.value) {
    groupedBuckets.get(normalizeProductGroup(p.category))?.push(p);
  }
  for (const f of frontDocs.value) {
    groupedBuckets.get(normalizeFrontGroup(f.category))?.push(f);
  }

  const flat: IndexedDocItem[] = [];
  let seq = 1;
  for (const meta of DOC_GROUPS) {
    const bucket = groupedBuckets.get(meta.key) ?? [];
    for (const raw of bucket) {
      const idx = seq++;
      const indexLabel = formatIndex(idx);
      if ("product_id" in raw) {
        flat.push({
          key: `product:${raw.product_id}`,
          kind: "product",
          index: idx,
          indexLabel,
          groupKey: meta.key,
          title: raw.name,
          subtitle: `${raw.product_id} · ${raw.path}`,
          enabled: raw.enabled,
          product: raw,
        });
      } else {
        flat.push({
          key: `front:${raw.name}`,
          kind: "front",
          index: idx,
          indexLabel,
          groupKey: meta.key,
          title: raw.name,
          subtitle: `${raw.protocol} · :${raw.port}`,
          enabled: raw.enabled,
          front: raw,
        });
      }
    }
  }
  return flat;
});

function matchesKeyword(item: IndexedDocItem, kw: string): boolean {
  if (!kw) {
    return true;
  }
  const normalizedIdx = `#${item.indexLabel}`;
  if (
    item.indexLabel.includes(kw) ||
    normalizedIdx.includes(kw) ||
    item.title.toLowerCase().includes(kw) ||
    item.subtitle.toLowerCase().includes(kw)
  ) {
    return true;
  }
  if (item.kind === "product") {
    const d = item.product;
    return (
      d.product_id.toLowerCase().includes(kw) ||
      d.category_label.toLowerCase().includes(kw) ||
      d.summary.toLowerCase().includes(kw) ||
      d.request_fields.some(
        (f) =>
          f.name.toLowerCase().includes(kw) ||
          f.description.toLowerCase().includes(kw),
      ) ||
      d.response_fields.some(
        (f) =>
          f.name.toLowerCase().includes(kw) ||
          f.description.toLowerCase().includes(kw),
      )
    );
  }
  const f = item.front;
  return (
    f.name.toLowerCase().includes(kw) ||
    f.protocol.toLowerCase().includes(kw) ||
    f.summary.toLowerCase().includes(kw) ||
    f.endpoints.some(
      (ep) =>
        ep.path.toLowerCase().includes(kw) ||
        ep.description.toLowerCase().includes(kw),
    )
  );
}

const filteredItems = computed<IndexedDocItem[]>(() => {
  const kw = keyword.value.trim().toLowerCase();
  if (!kw) {
    return allIndexedItems.value;
  }
  return allIndexedItems.value.filter((item) => matchesKeyword(item, kw));
});

const groupedVisibleDocs = computed<IndexedDocGroup[]>(() => {
  const byGroup = new Map<DocGroupKey, IndexedDocItem[]>();
  for (const item of filteredItems.value) {
    const list = byGroup.get(item.groupKey);
    if (list) {
      list.push(item);
    } else {
      byGroup.set(item.groupKey, [item]);
    }
  }
  const groups: IndexedDocGroup[] = [];
  for (const meta of DOC_GROUPS) {
    const items = byGroup.get(meta.key);
    if (items && items.length > 0) {
      groups.push({ meta, items });
    }
  }
  return groups;
});

const activeItem = computed<IndexedDocItem | undefined>(() => {
  const found = filteredItems.value.find((item) => item.key === selectedKey.value);
  return found ?? filteredItems.value[0];
});

const activePosition = computed(() => {
  const current = activeItem.value;
  if (!current) {
    return -1;
  }
  return filteredItems.value.findIndex((item) => item.key === current.key);
});

const activeGroupMeta = computed<DocGroupMeta | undefined>(() => {
  const current = activeItem.value;
  if (!current) {
    return undefined;
  }
  return DOC_GROUPS.find((g) => g.key === current.groupKey);
});

const allExpanded = computed(() =>
  DOC_GROUPS.every((g) => expandedGroups[g.key]),
);

function toggleGroup(key: DocGroupKey): void {
  expandedGroups[key] = !expandedGroups[key];
}

function setAllGroups(open: boolean): void {
  for (const g of DOC_GROUPS) {
    expandedGroups[g.key] = open;
  }
}

function selectItem(item: IndexedDocItem): void {
  selectedKey.value = item.key;
}

function stepSelection(delta: number): void {
  const pos = activePosition.value;
  if (pos < 0) {
    return;
  }
  const next = filteredItems.value[pos + delta];
  if (next) {
    selectedKey.value = next.key;
  }
}

async function loadAllDocs(): Promise<void> {
  loading.value = true;
  try {
    const [fRes, pRes] = await Promise.all([
      fetchFrontDocs(),
      fetchProductDocs(),
    ]);
    frontDocs.value = fRes.items;
    productDocs.value = pRes.items;
    if (!selectedKey.value && allIndexedItems.value[0]) {
      selectedKey.value = allIndexedItems.value[0].key;
    }
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "接口文档读取失败", "error");
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  void loadAllDocs();
});
</script>

<template>
  <div class="grid min-w-0 items-start gap-4 lg:grid-cols-[330px_minmax(0,1fr)]">
    <aside class="min-w-0 space-y-2.5 lg:sticky lg:top-20">
      <UiCard padding="sm" test-id="docs-index-card">
        <div class="space-y-2.5">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2">
              <h2 class="text-sm font-semibold text-slate-900">接口目录索引</h2>
              <UiBadge tone="info" test-id="docs-total-badge">
                {{ filteredItems.length }} / {{ allIndexedItems.length }}
              </UiBadge>
            </div>
            <div class="flex items-center gap-1.5">
              <UiButton
                size="sm"
                variant="ghost"
                test-id="docs-toggle-all-groups"
                @click="setAllGroups(!allExpanded)"
              >
                {{ allExpanded ? "全部折叠" : "全部展开" }}
              </UiButton>
              <UiButton
                size="sm"
                variant="secondary"
                :loading="loading"
                test-id="docs-refresh-btn"
                @click="loadAllDocs"
              >
                刷新
              </UiButton>
            </div>
          </div>

          <UiInput
            v-model="keyword"
            type="search"
            placeholder="搜索序号、接口名、编号、协议或字段"
            test-id="docs-search-input"
          />

          <div class="flex items-center justify-between gap-2 lg:hidden">
            <span class="truncate text-xs text-slate-500">
              当前：{{ activeItem ? `#${activeItem.indexLabel} ${activeItem.title}` : "未选中" }}
            </span>
            <UiButton
              size="sm"
              variant="secondary"
              test-id="docs-mobile-index-toggle"
              @click="mobileIndexOpen = !mobileIndexOpen"
            >
              {{ mobileIndexOpen ? "收起目录" : "展开目录" }}
            </UiButton>
          </div>

          <nav
            aria-label="接口目录索引"
            data-testid="docs-index-list"
            class="space-y-2 overflow-y-auto pr-0.5 lg:block lg:max-h-[calc(100vh-14.5rem)]"
            :class="mobileIndexOpen ? 'max-h-72 block' : 'hidden'"
          >
            <div
              v-if="groupedVisibleDocs.length === 0"
              class="rounded-lg border border-dashed border-slate-200 py-6 text-center text-xs text-slate-500"
            >
              没有匹配的接口文档
            </div>

            <div
              v-for="group in groupedVisibleDocs"
              :key="group.meta.key"
              :data-testid="`docs-group-${group.meta.key}`"
              class="rounded-lg border border-slate-200/90 bg-slate-50/50"
            >
              <button
                type="button"
                :data-testid="`docs-group-toggle-${group.meta.key}`"
                class="flex w-full cursor-pointer items-center justify-between gap-2 px-2.5 py-2 text-left text-xs font-semibold text-slate-800 transition-colors hover:bg-slate-100/80 select-none"
                @click="toggleGroup(group.meta.key)"
              >
                <div class="flex min-w-0 items-center gap-1.5">
                  <span
                    class="h-2 w-2 shrink-0 rounded-full"
                    :class="group.meta.dotClass"
                  />
                  <span class="truncate">{{ group.meta.label }}</span>
                  <span
                    class="shrink-0 rounded border px-1 py-0.5 text-[10px] font-medium leading-none"
                    :class="group.meta.badgeClass"
                  >
                    {{ group.meta.sectionTag }}
                  </span>
                </div>
                <div class="flex shrink-0 items-center gap-1.5 text-[11px] font-normal text-slate-500">
                  <span class="font-mono">{{ group.items.length }}</span>
                  <span aria-hidden="true">{{ expandedGroups[group.meta.key] || keyword.trim() ? "▾" : "▸" }}</span>
                </div>
              </button>

              <div
                v-show="expandedGroups[group.meta.key] || keyword.trim().length > 0"
                class="space-y-1 border-t border-slate-200/80 bg-white p-1.5"
              >
                <button
                  v-for="item in group.items"
                  :key="item.key"
                  type="button"
                  :data-testid="
                    item.kind === 'product'
                      ? `docs-product-${item.product.product_id}`
                      : `docs-front-${item.front.name}`
                  "
                  class="flex w-full cursor-pointer items-center gap-2 rounded-md border px-2 py-1.5 text-left text-xs transition-all duration-150 select-none active:scale-[0.99]"
                  :class="
                    activeItem?.key === item.key
                      ? 'border-slate-900 bg-slate-900 text-white shadow-2xs'
                      : 'border-transparent bg-white text-slate-700 hover:border-slate-200 hover:bg-slate-50'
                  "
                  @click="selectItem(item)"
                >
                  <span
                    class="shrink-0 rounded px-1 py-0.5 font-mono text-[10px] font-semibold"
                    :class="
                      activeItem?.key === item.key
                        ? 'bg-slate-700 text-slate-100'
                        : 'bg-slate-100 text-slate-600'
                    "
                  >
                    {{ item.indexLabel }}
                  </span>
                  <div class="min-w-0 flex-1">
                    <div class="truncate font-medium leading-tight">
                      {{ item.title }}
                    </div>
                    <div
                      class="mt-0.5 truncate font-mono text-[10px] leading-tight"
                      :class="
                        activeItem?.key === item.key
                          ? 'text-slate-300'
                          : 'text-slate-500'
                      "
                    >
                      {{ item.subtitle }}
                    </div>
                  </div>
                  <span
                    class="h-2 w-2 shrink-0 rounded-full"
                    :class="item.enabled ? 'bg-emerald-500' : 'bg-slate-300'"
                    :title="item.enabled ? '运行中' : '已停用'"
                  />
                </button>
              </div>
            </div>
          </nav>
        </div>
      </UiCard>
    </aside>

    <section
      v-if="activeItem && activeItem.kind === 'product'"
      class="min-w-0 space-y-3"
      data-testid="docs-detail-pane"
    >
      <UiCard padding="sm">
        <div class="min-w-0 space-y-2.5">
          <div class="flex flex-wrap items-start justify-between gap-2">
            <div class="flex min-w-0 flex-wrap items-center gap-2">
              <span class="rounded-md bg-slate-900 px-2 py-0.5 font-mono text-xs font-semibold text-white">
                #{{ activeItem.indexLabel }}
              </span>
              <span class="rounded-md border border-slate-200 bg-slate-100 px-2 py-0.5 font-mono text-xs font-semibold text-slate-800">
                {{ activeItem.product.product_id }}
              </span>
              <h1 class="break-words text-base font-semibold text-slate-900">
                {{ activeItem.product.name }}
              </h1>
              <span
                v-if="activeGroupMeta"
                class="rounded-full border px-2 py-0.5 text-[11px] font-medium"
                :class="activeGroupMeta.badgeClass"
              >
                {{ activeGroupMeta.label }}
              </span>
              <UiBadge :tone="activeItem.product.enabled ? 'success' : 'neutral'">
                {{ activeItem.product.enabled ? "运行中" : "已停用" }}
              </UiBadge>
              <UiBadge tone="neutral">
                随机样本 {{ activeItem.product.sample_count }} 条
              </UiBadge>
              <UiBadge v-if="activeItem.product.is_async" tone="warning">
                异步回调报告
              </UiBadge>
            </div>

            <div class="flex shrink-0 items-center gap-1.5">
              <UiButton
                size="sm"
                variant="secondary"
                :disabled="activePosition <= 0"
                test-id="docs-prev-btn"
                @click="stepSelection(-1)"
              >
                上一项
              </UiButton>
              <UiButton
                size="sm"
                variant="secondary"
                :disabled="activePosition < 0 || activePosition >= filteredItems.length - 1"
                test-id="docs-next-btn"
                @click="stepSelection(1)"
              >
                下一项
              </UiButton>
            </div>
          </div>

          <p class="text-xs leading-relaxed text-slate-600">
            {{ activeItem.product.summary }}
          </p>

          <div class="grid gap-2 rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs sm:grid-cols-2">
            <div class="min-w-0">
              <span class="font-medium text-slate-500">第一步 · 获取令牌：</span>
              <code class="mt-0.5 block break-all font-mono text-slate-900">
                {{ activeItem.product.token_endpoint }}
              </code>
            </div>
            <div class="min-w-0">
              <span class="font-medium text-slate-500">第二步 · 业务调用：</span>
              <code class="mt-0.5 block break-all font-mono text-slate-900">
                {{ activeItem.product.call_endpoint }}
              </code>
            </div>
          </div>
        </div>
      </UiCard>

      <UiCard title="请求与响应字段明细" padding="sm">
        <div class="min-w-0 space-y-4">
          <div class="min-w-0 space-y-1.5">
            <div class="flex items-center justify-between">
              <h3 class="text-xs font-semibold text-slate-700">
                业务请求参数（customBody）
              </h3>
              <span class="font-mono text-[11px] text-slate-400">
                {{ activeItem.product.request_fields.length }} 项
              </span>
            </div>

            <div class="space-y-1.5 sm:hidden">
              <div
                v-for="f in activeItem.product.request_fields"
                :key="f.name"
                class="rounded-lg border border-slate-200 bg-slate-50/70 p-2 text-xs"
              >
                <div class="flex flex-wrap items-center justify-between gap-1.5">
                  <span class="font-mono font-semibold text-slate-900">{{ f.name }}</span>
                  <div class="flex items-center gap-1">
                    <UiBadge :tone="f.required ? 'warning' : 'neutral'">
                      {{ f.required ? "必填" : "选填" }}
                    </UiBadge>
                    <UiBadge tone="info">{{ f.field_type }}</UiBadge>
                  </div>
                </div>
                <p class="mt-1 break-words text-slate-600">{{ f.description }}</p>
              </div>
            </div>

            <div class="hidden min-w-0 overflow-hidden rounded-lg border border-slate-200 sm:block">
              <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
                <thead class="bg-slate-50 text-slate-600">
                  <tr>
                    <th class="w-36 px-2.5 py-1.5 font-medium">字段名</th>
                    <th class="w-20 whitespace-nowrap px-2.5 py-1.5 font-medium">是否必填</th>
                    <th class="w-32 px-2.5 py-1.5 font-medium">数据类型</th>
                    <th class="px-2.5 py-1.5 font-medium">说明</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-slate-100">
                  <tr v-for="f in activeItem.product.request_fields" :key="f.name">
                    <td class="break-all px-2.5 py-1.5 font-mono font-semibold text-slate-900">
                      {{ f.name }}
                    </td>
                    <td class="whitespace-nowrap px-2.5 py-1.5">
                      <UiBadge :tone="f.required ? 'warning' : 'neutral'">
                        {{ f.required ? "必填" : "选填" }}
                      </UiBadge>
                    </td>
                    <td class="break-words px-2.5 py-1.5 font-mono text-slate-600">
                      {{ f.field_type }}
                    </td>
                    <td class="break-words px-2.5 py-1.5 text-slate-700">
                      {{ f.description }}
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>

          <div class="min-w-0 space-y-1.5">
            <div class="flex items-center justify-between">
              <h3 class="text-xs font-semibold text-slate-700">
                业务响应参数（resultBody）
              </h3>
              <span class="font-mono text-[11px] text-slate-400">
                {{ activeItem.product.response_fields.length }} 项
              </span>
            </div>

            <div class="space-y-1.5 sm:hidden">
              <div
                v-for="f in activeItem.product.response_fields"
                :key="f.name"
                class="rounded-lg border border-slate-200 bg-slate-50/70 p-2 text-xs"
              >
                <div class="flex flex-wrap items-center justify-between gap-1.5">
                  <span class="font-mono font-semibold text-slate-900">{{ f.name }}</span>
                  <UiBadge tone="info">{{ f.field_type }}</UiBadge>
                </div>
                <p class="mt-1 break-words text-slate-600">{{ f.description }}</p>
              </div>
            </div>

            <div class="hidden min-w-0 overflow-hidden rounded-lg border border-slate-200 sm:block">
              <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
                <thead class="bg-slate-50 text-slate-600">
                  <tr>
                    <th class="w-44 px-2.5 py-1.5 font-medium">字段名</th>
                    <th class="w-32 px-2.5 py-1.5 font-medium">数据类型</th>
                    <th class="px-2.5 py-1.5 font-medium">说明</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-slate-100">
                  <tr v-for="f in activeItem.product.response_fields" :key="f.name">
                    <td class="break-all px-2.5 py-1.5 font-mono font-semibold text-slate-900">
                      {{ f.name }}
                    </td>
                    <td class="break-words px-2.5 py-1.5 font-mono text-slate-600">
                      {{ f.field_type }}
                    </td>
                    <td class="break-words px-2.5 py-1.5 text-slate-700">
                      {{ f.description }}
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>

          <div class="min-w-0 space-y-1.5">
            <h3 class="text-xs font-semibold text-slate-700">状态码说明</h3>
            <div class="grid gap-1.5 sm:grid-cols-2">
              <div
                v-for="sc in activeItem.product.status_codes"
                :key="sc.code"
                class="flex items-start gap-2 rounded-lg border border-slate-200 bg-slate-50/60 px-2.5 py-1.5 text-xs"
              >
                <span class="shrink-0 rounded bg-slate-200/80 px-1.5 py-0.5 font-mono font-semibold text-slate-900">
                  {{ sc.code }}
                </span>
                <span class="min-w-0 break-words text-slate-700">{{ sc.description }}</span>
              </div>
            </div>
          </div>
        </div>
      </UiCard>

      <UiCard title="格式化报文与调用示例" padding="sm">
        <div class="min-w-0 space-y-3">
          <UiCodeBlock
            :code="activeItem.product.request_example"
            label="请求报文示例 (JSON)"
            language="json"
            max-height-class="max-h-72"
          />
          <UiCodeBlock
            :code="activeItem.product.response_example"
            label="响应报文示例 (JSON)"
            language="json"
            max-height-class="max-h-72"
          />
          <UiCodeBlock
            :code="activeItem.product.curl_example"
            label="命令行调用示例 (curl)"
            language="bash"
            max-height-class="max-h-60"
          />
        </div>
      </UiCard>
    </section>

    <section
      v-else-if="activeItem && activeItem.kind === 'front'"
      class="min-w-0 space-y-3"
      data-testid="docs-detail-pane"
    >
      <UiCard padding="sm">
        <div class="min-w-0 space-y-2">
          <div class="flex flex-wrap items-start justify-between gap-2">
            <div class="flex min-w-0 flex-wrap items-center gap-2">
              <span class="rounded-md bg-slate-900 px-2 py-0.5 font-mono text-xs font-semibold text-white">
                #{{ activeItem.indexLabel }}
              </span>
              <h1 class="break-all font-mono text-base font-semibold text-slate-900">
                {{ activeItem.front.name }}
              </h1>
              <span
                v-if="activeGroupMeta"
                class="rounded-full border px-2 py-0.5 text-[11px] font-medium"
                :class="activeGroupMeta.badgeClass"
              >
                {{ activeGroupMeta.label }}
              </span>
              <UiBadge tone="info">{{ activeItem.front.protocol }}</UiBadge>
              <UiBadge :tone="activeItem.front.enabled ? 'success' : 'neutral'">
                {{ activeItem.front.enabled ? "运行中" : "已停用" }}
              </UiBadge>
            </div>

            <div class="flex shrink-0 items-center gap-1.5">
              <UiButton
                size="sm"
                variant="secondary"
                :disabled="activePosition <= 0"
                test-id="docs-prev-btn"
                @click="stepSelection(-1)"
              >
                上一项
              </UiButton>
              <UiButton
                size="sm"
                variant="secondary"
                :disabled="activePosition < 0 || activePosition >= filteredItems.length - 1"
                test-id="docs-next-btn"
                @click="stepSelection(1)"
              >
                下一项
              </UiButton>
            </div>
          </div>

          <p class="text-xs leading-relaxed text-slate-600">
            {{ activeItem.front.summary }}
          </p>
          <p class="break-words text-xs text-slate-500">
            监听地址：<code class="font-mono text-slate-800">{{ activeItem.front.host }}:{{ activeItem.front.port }}</code>
            <span v-if="activeItem.front.auth_notes"> · 鉴权说明：{{ activeItem.front.auth_notes }}</span>
          </p>
        </div>
      </UiCard>

      <UiCard
        v-for="(ep, idx) in activeItem.front.endpoints"
        :key="`${ep.method}-${ep.path}-${idx}`"
        :test-id="`docs-endpoint-${idx}`"
        padding="sm"
      >
        <div class="min-w-0 space-y-2.5">
          <div class="flex flex-wrap items-center gap-2">
            <UiBadge tone="info">{{ ep.method }}</UiBadge>
            <code class="break-all font-mono text-xs font-semibold text-slate-900">
              {{ ep.path }}
            </code>
            <span class="break-words text-xs text-slate-600">{{ ep.description }}</span>
          </div>

          <UiCodeBlock
            v-if="ep.request_example"
            :code="ep.request_example"
            label="请求报文示例"
            max-height-class="max-h-72"
          />

          <UiCodeBlock
            v-if="ep.response_example"
            :code="ep.response_example"
            label="响应报文示例"
            max-height-class="max-h-72"
          />

          <UiCodeBlock
            v-if="ep.curl_example"
            :code="ep.curl_example"
            label="命令行调用示例"
            language="bash"
            max-height-class="max-h-60"
            :copy-test-id="`copy-curl-${idx}`"
          />
        </div>
      </UiCard>
    </section>

    <UiCard v-else padding="sm" test-id="docs-detail-pane">
      <div class="py-10 text-center text-sm text-slate-500">
        {{ loading ? "正在读取接口文档…" : "没有匹配的接口文档" }}
      </div>
    </UiCard>
  </div>
</template>
