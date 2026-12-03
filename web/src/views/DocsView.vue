<script setup lang="ts">
import { computed, onMounted, ref } from "vue";

import { fetchFrontDocs, fetchProductDocs } from "../api/docs";
import { ApiRequestError } from "../api/http";
import type { FrontDoc, ProductDoc } from "../api/types";
import UiBadge from "../components/ui/UiBadge.vue";
import UiButton from "../components/ui/UiButton.vue";
import UiCard from "../components/ui/UiCard.vue";
import UiCodeBlock from "../components/ui/UiCodeBlock.vue";
import UiInput from "../components/ui/UiInput.vue";
import UiSelect from "../components/ui/UiSelect.vue";
import UiTabs from "../components/ui/UiTabs.vue";
import { useToast } from "../composables/useToast";

const { push } = useToast();

const docTabs = [
  { value: "products", label: "信封业务产品接口 (64)", testId: "docs-tab-products" },
  { value: "fronts", label: "多协议接入面与鉴权 (15)", testId: "docs-tab-fronts" },
] as const;

const frontCategoryOptions = [
  { value: "all", label: "全部协议面" },
  { value: "core", label: "核心业务接入面 (9)" },
  { value: "envelope", label: "信封协议接入面 (6)" },
] as const;

const activeSection = ref("products");
const loading = ref(false);

const frontDocs = ref<FrontDoc[]>([]);
const selectedFrontName = ref("");
const frontCategoryFilter = ref("all");
const frontKeyword = ref("");

const productDocs = ref<ProductDoc[]>([]);
const selectedProductId = ref("");
const productCategoryFilter = ref("all");
const productKeyword = ref("");

const productCategoryOptions = computed(() => {
  const counts: Record<string, number> = {};
  for (const item of productDocs.value) {
    counts[item.category] = (counts[item.category] ?? 0) + 1;
  }
  return [
    { value: "all", label: `全部业务类别 (${productDocs.value.length})` },
    { value: "vehicle_info", label: `车辆基础与估值 (${counts.vehicle_info ?? 0})` },
    { value: "insurance_fraud", label: `车险核保与反欺诈 (${counts.insurance_fraud ?? 0})` },
    { value: "identity_face", label: `身份与人像核验 (${counts.identity_face ?? 0})` },
    { value: "location_transport", label: `定位轨迹与运政 (${counts.location_transport ?? 0})` },
    { value: "enterprise_credit", label: `企业工商与征信 (${counts.enterprise_credit ?? 0})` },
    { value: "async_report", label: `异步报告与下载 (${counts.async_report ?? 0})` },
  ];
});

const filteredProducts = computed(() => {
  const kw = productKeyword.value.trim().toLowerCase();
  return productDocs.value.filter((d) => {
    if (
      productCategoryFilter.value !== "all" &&
      d.category !== productCategoryFilter.value
    ) {
      return false;
    }
    if (!kw) {
      return true;
    }
    return (
      d.product_id.toLowerCase().includes(kw) ||
      d.name.toLowerCase().includes(kw) ||
      d.path.toLowerCase().includes(kw) ||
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
  });
});

const activeProduct = computed<ProductDoc | undefined>(() => {
  const found = filteredProducts.value.find(
    (d) => d.product_id === selectedProductId.value,
  );
  return found ?? filteredProducts.value[0];
});

const mobileProductSelectOptions = computed(() =>
  filteredProducts.value.map((d) => ({
    value: d.product_id,
    label: `${d.product_id} · ${d.name}`,
  })),
);

const filteredFronts = computed(() => {
  const kw = frontKeyword.value.trim().toLowerCase();
  return frontDocs.value.filter((d) => {
    if (
      frontCategoryFilter.value !== "all" &&
      d.category !== frontCategoryFilter.value
    ) {
      return false;
    }
    if (!kw) {
      return true;
    }
    return (
      d.name.toLowerCase().includes(kw) ||
      d.protocol.toLowerCase().includes(kw) ||
      d.summary.toLowerCase().includes(kw)
    );
  });
});

const activeFront = computed<FrontDoc | undefined>(() => {
  const found = filteredFronts.value.find(
    (d) => d.name === selectedFrontName.value,
  );
  return found ?? filteredFronts.value[0];
});

const mobileFrontSelectOptions = computed(() =>
  filteredFronts.value.map((d) => ({
    value: d.name,
    label: `${d.name} (${d.protocol} · :${d.port})`,
  })),
);

async function loadAllDocs(): Promise<void> {
  loading.value = true;
  try {
    const [fRes, pRes] = await Promise.all([
      fetchFrontDocs(),
      fetchProductDocs(),
    ]);
    frontDocs.value = fRes.items;
    productDocs.value = pRes.items;
    if (!selectedFrontName.value && fRes.items[0]) {
      selectedFrontName.value = fRes.items[0].name;
    }
    if (!selectedProductId.value && pRes.items[0]) {
      selectedProductId.value = pRes.items[0].product_id;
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
  <div class="min-w-0 space-y-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <UiTabs
        v-model="activeSection"
        :items="docTabs"
      />
      <UiButton
        size="sm"
        variant="secondary"
        :loading="loading"
        test-id="docs-refresh-btn"
        @click="loadAllDocs"
      >
        刷新文档
      </UiButton>
    </div>

    <div
      v-if="activeSection === 'products'"
      class="grid min-w-0 gap-5 lg:grid-cols-[300px_minmax(0,1fr)]"
    >
      <aside class="min-w-0 space-y-3">
        <UiCard padding="sm">
          <div class="space-y-3">
            <UiSelect
              v-model="productCategoryFilter"
              :options="productCategoryOptions"
              label="业务分类"
              test-id="docs-product-category-select"
            />
            <UiInput
              v-model="productKeyword"
              type="search"
              label="搜索产品接口"
              placeholder="输入编号、接口名或参数字段"
              test-id="docs-product-search-input"
            />
            <div v-if="mobileProductSelectOptions.length > 0" class="lg:hidden">
              <UiSelect
                :model-value="activeProduct?.product_id ?? ''"
                :options="mobileProductSelectOptions"
                label="快速切换接口"
                @update:model-value="(v) => (selectedProductId = v)"
              />
            </div>
          </div>
        </UiCard>

        <div class="hidden max-h-[70vh] space-y-1.5 overflow-y-auto pr-1 lg:block">
          <button
            v-for="item in filteredProducts"
            :key="item.product_id"
            type="button"
            :data-testid="`docs-product-${item.product_id}`"
            class="flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg border px-3 py-2 text-left text-xs transition-all duration-150 select-none active:scale-[0.99]"
            :class="
              activeProduct?.product_id === item.product_id
                ? 'border-slate-900 bg-slate-900 text-white shadow-xs'
                : 'border-slate-200 bg-white text-slate-700 hover:border-slate-300 hover:bg-slate-50'
            "
            @click="selectedProductId = item.product_id"
          >
            <div class="min-w-0">
              <div class="flex items-center gap-1.5">
                <span class="font-mono text-[11px] opacity-80">{{ item.product_id }}</span>
                <span class="truncate font-semibold">{{ item.name }}</span>
              </div>
              <div
                class="mt-0.5 truncate text-[11px]"
                :class="
                  activeProduct?.product_id === item.product_id
                    ? 'text-slate-300'
                    : 'text-slate-500'
                "
              >
                {{ item.category_label }} · {{ item.path }}
              </div>
            </div>
            <UiBadge :tone="item.enabled ? 'success' : 'neutral'">
              {{ item.enabled ? "运行中" : "已停用" }}
            </UiBadge>
          </button>
        </div>
      </aside>

      <section
        v-if="activeProduct"
        class="min-w-0 space-y-4"
        data-testid="docs-detail-pane"
      >
        <UiCard>
          <div class="min-w-0 space-y-2.5">
            <div class="flex flex-wrap items-center gap-2">
              <span class="rounded-md bg-slate-900 px-2 py-0.5 font-mono text-xs font-semibold text-white">
                {{ activeProduct.product_id }}
              </span>
              <h1 class="break-words text-lg font-semibold text-slate-900">
                {{ activeProduct.name }}
              </h1>
              <UiBadge tone="info">{{ activeProduct.category_label }}</UiBadge>
              <UiBadge :tone="activeProduct.enabled ? 'success' : 'neutral'">
                {{ activeProduct.enabled ? "运行中" : "已停用" }}
              </UiBadge>
              <UiBadge tone="neutral">随机样本 {{ activeProduct.sample_count }} 条</UiBadge>
              <UiBadge v-if="activeProduct.is_async" tone="warning">异步回调报告</UiBadge>
            </div>

            <p class="text-sm leading-relaxed text-slate-700">
              {{ activeProduct.summary }}
            </p>

            <div class="grid gap-2 rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs sm:grid-cols-2">
              <div class="min-w-0">
                <span class="font-medium text-slate-600">第一步 · 获取令牌：</span>
                <code class="mt-0.5 block break-all font-mono text-slate-900">
                  {{ activeProduct.token_endpoint }}
                </code>
              </div>
              <div class="min-w-0">
                <span class="font-medium text-slate-600">第二步 · 业务调用：</span>
                <code class="mt-0.5 block break-all font-mono text-slate-900">
                  {{ activeProduct.call_endpoint }}
                </code>
              </div>
            </div>
          </div>
        </UiCard>

        <UiCard title="业务请求参数（customBody 字段明细）">
          <div class="space-y-2 sm:hidden">
            <div
              v-for="f in activeProduct.request_fields"
              :key="f.name"
              class="rounded-lg border border-slate-200 bg-slate-50/70 p-2.5 text-xs"
            >
              <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="font-mono font-semibold text-slate-900">{{ f.name }}</span>
                <div class="flex items-center gap-1.5">
                  <UiBadge :tone="f.required ? 'warning' : 'neutral'">
                    {{ f.required ? "必填" : "选填" }}
                  </UiBadge>
                  <UiBadge tone="info">{{ f.field_type }}</UiBadge>
                </div>
              </div>
              <p class="mt-1 break-words text-slate-600">{{ f.description }}</p>
            </div>
          </div>

          <div class="hidden min-w-0 sm:block">
            <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
              <thead class="bg-slate-50 text-slate-600">
                <tr>
                  <th class="w-36 px-3 py-2 font-medium">字段名</th>
                  <th class="w-20 px-3 py-2 font-medium">是否必填</th>
                  <th class="w-24 px-3 py-2 font-medium">数据类型</th>
                  <th class="px-3 py-2 font-medium">说明</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-for="f in activeProduct.request_fields" :key="f.name">
                  <td class="break-all px-3 py-2 font-mono font-semibold text-slate-900">
                    {{ f.name }}
                  </td>
                  <td class="px-3 py-2">
                    <UiBadge :tone="f.required ? 'warning' : 'neutral'">
                      {{ f.required ? "必填" : "选填" }}
                    </UiBadge>
                  </td>
                  <td class="break-all px-3 py-2 font-mono text-slate-600">
                    {{ f.field_type }}
                  </td>
                  <td class="break-words px-3 py-2 text-slate-700">
                    {{ f.description }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </UiCard>

        <UiCard title="业务响应参数（resultBody 字段明细）">
          <div class="space-y-2 sm:hidden">
            <div
              v-for="f in activeProduct.response_fields"
              :key="f.name"
              class="rounded-lg border border-slate-200 bg-slate-50/70 p-2.5 text-xs"
            >
              <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="font-mono font-semibold text-slate-900">{{ f.name }}</span>
                <UiBadge tone="info">{{ f.field_type }}</UiBadge>
              </div>
              <p class="mt-1 break-words text-slate-600">{{ f.description }}</p>
            </div>
          </div>

          <div class="hidden min-w-0 sm:block">
            <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
              <thead class="bg-slate-50 text-slate-600">
                <tr>
                  <th class="w-44 px-3 py-2 font-medium">字段名</th>
                  <th class="w-28 px-3 py-2 font-medium">数据类型</th>
                  <th class="px-3 py-2 font-medium">说明</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-for="f in activeProduct.response_fields" :key="f.name">
                  <td class="break-all px-3 py-2 font-mono font-semibold text-slate-900">
                    {{ f.name }}
                  </td>
                  <td class="break-all px-3 py-2 font-mono text-slate-600">
                    {{ f.field_type }}
                  </td>
                  <td class="break-words px-3 py-2 text-slate-700">
                    {{ f.description }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </UiCard>

        <UiCard title="状态码说明">
          <div class="grid gap-2 sm:grid-cols-2">
            <div
              v-for="sc in activeProduct.status_codes"
              :key="sc.code"
              class="flex items-start gap-2.5 rounded-lg border border-slate-200 bg-slate-50/60 p-2.5 text-xs"
            >
              <span class="shrink-0 rounded bg-slate-200/80 px-1.5 py-0.5 font-mono font-semibold text-slate-900">
                {{ sc.code }}
              </span>
              <span class="min-w-0 break-words text-slate-700">{{ sc.description }}</span>
            </div>
          </div>
        </UiCard>

        <UiCard title="格式化报文与调用示例">
          <div class="min-w-0 space-y-4">
            <UiCodeBlock
              :code="activeProduct.request_example"
              label="请求报文示例 (JSON)"
              language="json"
            />
            <UiCodeBlock
              :code="activeProduct.response_example"
              label="响应报文示例 (JSON)"
              language="json"
            />
            <UiCodeBlock
              :code="activeProduct.curl_example"
              label="命令行调用示例 (curl)"
              language="bash"
            />
          </div>
        </UiCard>
      </section>

      <UiCard v-else>
        <div class="py-10 text-center text-sm text-slate-500">没有匹配的业务产品文档</div>
      </UiCard>
    </div>

    <div
      v-else
      class="grid min-w-0 gap-5 lg:grid-cols-[280px_minmax(0,1fr)]"
    >
      <aside class="min-w-0 space-y-3">
        <UiCard padding="sm">
          <div class="space-y-3">
            <UiSelect
              v-model="frontCategoryFilter"
              :options="frontCategoryOptions"
              label="接入面分类"
              test-id="docs-category-select"
            />
            <UiInput
              v-model="frontKeyword"
              type="search"
              label="搜索协议接入面"
              placeholder="输入协议名称或接入面标识"
              test-id="docs-search-input"
            />
            <div v-if="mobileFrontSelectOptions.length > 0" class="lg:hidden">
              <UiSelect
                :model-value="activeFront?.name ?? ''"
                :options="mobileFrontSelectOptions"
                label="快速切换接入面"
                @update:model-value="(v) => (selectedFrontName = v)"
              />
            </div>
          </div>
        </UiCard>

        <div class="hidden space-y-1.5 lg:block">
          <button
            v-for="doc in filteredFronts"
            :key="doc.name"
            type="button"
            :data-testid="`docs-front-${doc.name}`"
            class="flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg border px-3 py-2 text-left text-xs transition-all duration-150 select-none active:scale-[0.99]"
            :class="
              activeFront?.name === doc.name
                ? 'border-slate-900 bg-slate-900 text-white shadow-xs'
                : 'border-slate-200 bg-white text-slate-700 hover:border-slate-300 hover:bg-slate-50'
            "
            @click="selectedFrontName = doc.name"
          >
            <div class="min-w-0">
              <div class="truncate font-mono font-semibold">{{ doc.name }}</div>
              <div
                class="truncate text-[11px]"
                :class="activeFront?.name === doc.name ? 'text-slate-300' : 'text-slate-500'"
              >
                {{ doc.protocol }} · :{{ doc.port }}
              </div>
            </div>
            <UiBadge :tone="doc.enabled ? 'success' : 'neutral'">
              {{ doc.enabled ? "运行中" : "已停用" }}
            </UiBadge>
          </button>
        </div>
      </aside>

      <section v-if="activeFront" class="min-w-0 space-y-4" data-testid="docs-detail-pane">
        <UiCard>
          <div class="min-w-0 space-y-1.5">
            <div class="flex flex-wrap items-center gap-2">
              <h1 class="break-all font-mono text-lg font-semibold text-slate-900">
                {{ activeFront.name }}
              </h1>
              <UiBadge tone="info">{{ activeFront.protocol }}</UiBadge>
              <UiBadge :tone="activeFront.enabled ? 'success' : 'neutral'">
                {{ activeFront.enabled ? "运行中" : "已停用" }}
              </UiBadge>
            </div>
            <p class="text-sm text-slate-700">{{ activeFront.summary }}</p>
            <p class="break-words text-xs text-slate-500">
              监听地址：<code class="font-mono text-slate-700">{{ activeFront.host }}:{{ activeFront.port }}</code>
              <span v-if="activeFront.auth_notes"> · 鉴权说明：{{ activeFront.auth_notes }}</span>
            </p>
          </div>
        </UiCard>

        <UiCard
          v-for="(ep, idx) in activeFront.endpoints"
          :key="`${ep.method}-${ep.path}-${idx}`"
          :test-id="`docs-endpoint-${idx}`"
        >
          <div class="min-w-0 space-y-3">
            <div class="flex flex-wrap items-center gap-2">
              <UiBadge tone="info">{{ ep.method }}</UiBadge>
              <code class="break-all font-mono text-sm font-semibold text-slate-900">
                {{ ep.path }}
              </code>
              <span class="break-words text-xs text-slate-600">{{ ep.description }}</span>
            </div>

            <UiCodeBlock
              v-if="ep.request_example"
              :code="ep.request_example"
              label="请求报文示例"
            />

            <UiCodeBlock
              v-if="ep.response_example"
              :code="ep.response_example"
              label="响应报文示例"
            />

            <UiCodeBlock
              v-if="ep.curl_example"
              :code="ep.curl_example"
              label="命令行调用示例"
              language="bash"
              :copy-test-id="`copy-curl-${idx}`"
            />
          </div>
        </UiCard>
      </section>

      <UiCard v-else>
        <div class="py-10 text-center text-sm text-slate-500">暂无协议面文档记录</div>
      </UiCard>
    </div>
  </div>
</template>
