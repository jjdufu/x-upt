<script setup lang="ts">
import { computed, reactive, ref } from "vue";

import type {
  LatencyPolicy,
  ProductBatchUpdatePayload,
  ProductStatus,
} from "../api/types";
import UiBadge from "./ui/UiBadge.vue";
import UiButton from "./ui/UiButton.vue";
import UiCard from "./ui/UiCard.vue";
import UiInput from "./ui/UiInput.vue";
import UiSelect from "./ui/UiSelect.vue";
import UiSwitch from "./ui/UiSwitch.vue";

const props = withDefaults(
  defineProps<{
    products: ReadonlyArray<ProductStatus>;
    busyKeys?: Record<string, boolean>;
    batchBusy?: boolean;
  }>(),
  {
    busyKeys: () => ({}),
    batchBusy: false,
  },
);

const emit = defineEmits<{
  toggleProduct: [product: ProductStatus, next: boolean];
  saveProductLatency: [product: ProductStatus, latency: LatencyPolicy];
  batchUpdate: [payload: ProductBatchUpdatePayload];
  openSamples: [product: ProductStatus];
}>();

const categoryFilter = ref("all");
const statusFilter = ref("all");
const keyword = ref("");
const editingId = ref<string | null>(null);
const draftLatency = reactive<LatencyPolicy>({
  enabled: false,
  min_ms: 20,
  max_ms: 100,
});

const batchLatencyOpen = ref(false);
const batchLatency = reactive<LatencyPolicy>({
  enabled: true,
  min_ms: 20,
  max_ms: 100,
});

const categoryOptions = computed(() => {
  const counts: Record<string, number> = {};
  for (const p of props.products) {
    counts[p.category] = (counts[p.category] ?? 0) + 1;
  }
  return [
    { value: "all", label: `全部类别 (${props.products.length})` },
    { value: "vehicle_info", label: `车辆基础与估值 (${counts.vehicle_info ?? 0})` },
    { value: "insurance_fraud", label: `车险核保与反欺诈 (${counts.insurance_fraud ?? 0})` },
    { value: "identity_face", label: `身份与人像核验 (${counts.identity_face ?? 0})` },
    { value: "location_transport", label: `定位轨迹与运政 (${counts.location_transport ?? 0})` },
    { value: "enterprise_credit", label: `企业工商与征信 (${counts.enterprise_credit ?? 0})` },
    { value: "async_report", label: `异步报告与下载 (${counts.async_report ?? 0})` },
  ];
});

const statusOptions = [
  { value: "all", label: "全部状态" },
  { value: "enabled", label: "仅运行中" },
  { value: "disabled", label: "仅已停用" },
] as const;

const enabledCount = computed(
  () => props.products.filter((p) => p.enabled).length,
);

const filteredProducts = computed(() => {
  const kw = keyword.value.trim().toLowerCase();
  return props.products.filter((p) => {
    if (categoryFilter.value !== "all" && p.category !== categoryFilter.value) {
      return false;
    }
    if (statusFilter.value === "enabled" && !p.enabled) {
      return false;
    }
    if (statusFilter.value === "disabled" && p.enabled) {
      return false;
    }
    if (kw.length > 0) {
      return (
        p.product_id.toLowerCase().includes(kw) ||
        p.name.toLowerCase().includes(kw) ||
        p.path.toLowerCase().includes(kw) ||
        p.category_label.toLowerCase().includes(kw)
      );
    }
    return true;
  });
});

function toggleEditLatency(product: ProductStatus): void {
  if (editingId.value === product.product_id) {
    editingId.value = null;
    return;
  }
  editingId.value = product.product_id;
  draftLatency.enabled = product.latency.enabled;
  draftLatency.min_ms = product.latency.min_ms;
  draftLatency.max_ms = product.latency.max_ms;
}

function handleSaveOneLatency(product: ProductStatus): void {
  emit("saveProductLatency", product, {
    enabled: draftLatency.enabled,
    min_ms: Number(draftLatency.min_ms),
    max_ms: Number(draftLatency.max_ms),
  });
  editingId.value = null;
}

function selectedCategoryOrNull(): string | null {
  return categoryFilter.value === "all" ? null : categoryFilter.value;
}

function triggerBatchEnable(next: boolean): void {
  emit("batchUpdate", {
    category: selectedCategoryOrNull(),
    enabled: next,
  });
}

function triggerBatchLatency(): void {
  emit("batchUpdate", {
    category: selectedCategoryOrNull(),
    latency: {
      enabled: batchLatency.enabled,
      min_ms: Number(batchLatency.min_ms),
      max_ms: Number(batchLatency.max_ms),
    },
  });
}
</script>

<template>
  <section class="min-w-0 space-y-3" data-testid="envelope-products-section">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex min-w-0 flex-wrap items-center gap-2">
        <h2 class="text-sm font-semibold text-slate-900">
          信封业务产品接口
        </h2>
        <UiBadge tone="info" test-id="products-enabled-badge">
          已启用 {{ enabledCount }} / {{ products.length }}
        </UiBadge>
        <span class="text-xs text-slate-500">
          支持单接口开关、随机时延调节与预设样本增删管理
        </span>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <UiButton
          size="sm"
          variant="secondary"
          :loading="batchBusy"
          test-id="products-batch-enable"
          @click="triggerBatchEnable(true)"
        >
          {{ categoryFilter === "all" ? "全部启用" : "本类启用" }}
        </UiButton>
        <UiButton
          size="sm"
          variant="secondary"
          :loading="batchBusy"
          test-id="products-batch-disable"
          @click="triggerBatchEnable(false)"
        >
          {{ categoryFilter === "all" ? "全部停用" : "本类停用" }}
        </UiButton>
        <UiButton
          size="sm"
          variant="secondary"
          test-id="products-batch-latency-toggle"
          @click="batchLatencyOpen = !batchLatencyOpen"
        >
          {{ batchLatencyOpen ? "收起批量时延" : "批量随机时延" }}
        </UiButton>
      </div>
    </div>

    <UiCard padding="sm">
      <div class="grid gap-3 md:grid-cols-3">
        <UiSelect
          v-model="categoryFilter"
          :options="categoryOptions"
          label="业务分类"
          test-id="product-category-filter"
        />
        <UiSelect
          v-model="statusFilter"
          :options="statusOptions"
          label="开关状态"
          test-id="product-status-filter"
        />
        <UiInput
          v-model="keyword"
          type="search"
          label="检索接口"
          placeholder="输入产品编号（如 30000105）或接口名称"
          test-id="product-search-input"
        />
      </div>

      <form
        v-if="batchLatencyOpen"
        data-testid="products-batch-latency-panel"
        class="mt-3 flex flex-wrap items-end justify-between gap-3 rounded-lg border border-slate-200 bg-slate-50/80 p-3"
        @submit.prevent="triggerBatchLatency"
      >
        <div class="flex flex-wrap items-end gap-3">
          <label class="flex items-center gap-2 pb-1.5 text-xs font-medium text-slate-700">
            <UiSwitch
              v-model="batchLatency.enabled"
              test-id="products-batch-latency-enabled"
              aria-label="批量启用独立随机时延"
            />
            <span>启用独立随机时延（作用于{{ categoryFilter === "all" ? "全部 64 项" : "当前分类" }}）</span>
          </label>
          <div class="w-28">
            <UiInput
              :model-value="batchLatency.min_ms"
              type="number"
              :min="0"
              :max="60000"
              label="最小延迟 (ms)"
              test-id="products-batch-latency-min"
              @update:model-value="(v) => (batchLatency.min_ms = Number(v))"
            />
          </div>
          <div class="w-28">
            <UiInput
              :model-value="batchLatency.max_ms"
              type="number"
              :min="0"
              :max="60000"
              label="最大延迟 (ms)"
              test-id="products-batch-latency-max"
              @update:model-value="(v) => (batchLatency.max_ms = Number(v))"
            />
          </div>
        </div>

        <UiButton
          type="submit"
          size="sm"
          variant="primary"
          :loading="batchBusy"
          test-id="products-batch-latency-apply"
        >
          批量应用时延
        </UiButton>
      </form>
    </UiCard>

    <div
      v-if="filteredProducts.length === 0"
      class="rounded-xl border border-slate-200 bg-white py-8 text-center text-xs text-slate-500"
    >
      没有匹配的业务产品接口
    </div>

    <div v-else class="grid gap-3 md:grid-cols-2 lg:grid-cols-3">
      <UiCard
        v-for="p in filteredProducts"
        :key="p.product_id"
        :test-id="`product-card-${p.product_id}`"
        padding="sm"
        full-height
      >
        <div class="flex items-start justify-between gap-2">
          <div class="min-w-0">
            <div class="flex flex-wrap items-center gap-1.5">
              <span class="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-xs font-semibold text-slate-800">
                {{ p.product_id }}
              </span>
              <span class="break-words text-sm font-semibold text-slate-900">
                {{ p.name }}
              </span>
              <UiBadge
                :tone="p.enabled ? 'success' : 'neutral'"
                :test-id="`product-badge-${p.product_id}`"
              >
                {{ p.enabled ? "运行中" : "已停用" }}
              </UiBadge>
            </div>
            <p class="mt-1 flex flex-wrap items-center gap-1.5 text-xs text-slate-500">
              <span>{{ p.category_label }}</span>
              <span>·</span>
              <span class="font-mono">{{ p.path }}</span>
              <UiBadge v-if="p.is_async" tone="warning">异步回调</UiBadge>
            </p>
            <div class="mt-2 flex flex-wrap items-center gap-1.5">
              <UiBadge
                :tone="p.latency.enabled ? 'info' : 'neutral'"
                :test-id="`product-latency-badge-${p.product_id}`"
              >
                {{
                  p.latency.enabled
                    ? `独立 ${p.latency.min_ms}–${p.latency.max_ms} ms`
                    : "跟随上层时延"
                }}
              </UiBadge>
              <UiBadge
                tone="neutral"
                :test-id="`product-samples-badge-${p.product_id}`"
              >
                随机样本 {{ p.sample_count }} 条
              </UiBadge>
            </div>
          </div>

          <UiSwitch
            :model-value="p.enabled"
            :disabled="Boolean(busyKeys[`product:${p.product_id}`])"
            :test-id="`product-switch-${p.product_id}`"
            :aria-label="`${p.product_id} ${p.name}`"
            @update:model-value="(next) => emit('toggleProduct', p, next)"
          />
        </div>

        <form
          v-if="editingId === p.product_id"
          :data-testid="`product-latency-panel-${p.product_id}`"
          class="mt-3 space-y-2.5 rounded-lg border border-slate-200 bg-slate-50/80 p-3"
          @submit.prevent="handleSaveOneLatency(p)"
        >
          <label class="flex items-center justify-between gap-2 text-xs font-medium text-slate-700">
            <span>启用独立随机时延</span>
            <UiSwitch
              v-model="draftLatency.enabled"
              :test-id="`product-latency-enabled-${p.product_id}`"
              aria-label="启用接口独立随机时延"
            />
          </label>
          <div class="grid grid-cols-2 gap-2">
            <UiInput
              :model-value="draftLatency.min_ms"
              type="number"
              :min="0"
              :max="60000"
              label="最小延迟 (ms)"
              :test-id="`product-latency-min-${p.product_id}`"
              @update:model-value="(v) => (draftLatency.min_ms = Number(v))"
            />
            <UiInput
              :model-value="draftLatency.max_ms"
              type="number"
              :min="0"
              :max="60000"
              label="最大延迟 (ms)"
              :test-id="`product-latency-max-${p.product_id}`"
              @update:model-value="(v) => (draftLatency.max_ms = Number(v))"
            />
          </div>
          <div class="flex justify-end pt-1">
            <UiButton
              type="submit"
              size="sm"
              variant="primary"
              :loading="Boolean(busyKeys[`product:${p.product_id}`])"
              :test-id="`product-latency-save-${p.product_id}`"
            >
              保存时延
            </UiButton>
          </div>
        </form>

        <div class="mt-auto flex flex-wrap items-center justify-end gap-2 border-t border-slate-100 pt-3">
          <UiButton
            size="sm"
            variant="secondary"
            :test-id="`product-samples-btn-${p.product_id}`"
            @click="emit('openSamples', p)"
          >
            预设样本 ({{ p.sample_count }})
          </UiButton>
          <UiButton
            size="sm"
            variant="secondary"
            :test-id="`product-latency-btn-${p.product_id}`"
            @click="toggleEditLatency(p)"
          >
            {{ editingId === p.product_id ? "收起时延" : "随机时延" }}
          </UiButton>
        </div>
      </UiCard>
    </div>
  </section>
</template>
