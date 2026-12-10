<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";

import {
  createProductSample,
  deleteProductSample,
  fetchProductSamples,
  resetProductSamples,
} from "../api/fronts";
import { ApiRequestError } from "../api/http";
import type { ProductSample, ProductStatus } from "../api/types";
import { useToast } from "../composables/useToast";
import UiBadge from "./ui/UiBadge.vue";
import UiButton from "./ui/UiButton.vue";
import UiCodeBlock from "./ui/UiCodeBlock.vue";
import UiDialog from "./ui/UiDialog.vue";
import UiInput from "./ui/UiInput.vue";
import UiSelect from "./ui/UiSelect.vue";

const props = defineProps<{
  open: boolean;
  product: ProductStatus | null;
}>();

const emit = defineEmits<{
  "update:open": [value: boolean];
  changed: [];
}>();

const { push } = useToast();

const loading = ref(false);
const mutating = ref(false);
const samples = ref<ProductSample[]>([]);
const keyword = ref("");
const sourceFilter = ref("all");
const page = ref(1);
const pageSize = 8;

const addOpen = ref(false);
const createForm = reactive({
  resultCode: 1000,
  bodyText: "{\n  \n}",
});

const sourceOptions = [
  { value: "all", label: "全部样本来源" },
  { value: "builtin", label: "内置预设样本" },
  { value: "custom", label: "自定义新增样本" },
] as const;

const builtinCount = computed(
  () => samples.value.filter((s) => s.source === "builtin").length,
);
const customCount = computed(
  () => samples.value.filter((s) => s.source === "custom").length,
);

const filteredSamples = computed(() => {
  const kw = keyword.value.trim().toLowerCase();
  return samples.value.filter((item) => {
    if (sourceFilter.value !== "all" && item.source !== sourceFilter.value) {
      return false;
    }
    if (!kw) {
      return true;
    }
    return (
      item.sample_id.toLowerCase().includes(kw) ||
      String(item.result_code).includes(kw) ||
      JSON.stringify(item.result_body).toLowerCase().includes(kw)
    );
  });
});

const totalPages = computed(() =>
  Math.max(1, Math.ceil(filteredSamples.value.length / pageSize)),
);

const pagedSamples = computed(() => {
  const safePage = Math.min(Math.max(1, page.value), totalPages.value);
  const start = (safePage - 1) * pageSize;
  return filteredSamples.value.slice(start, start + pageSize);
});

watch([keyword, sourceFilter], () => {
  page.value = 1;
});

watch(
  () => [props.open, props.product?.product_id] as const,
  ([isOpen, pid]) => {
    if (isOpen && pid) {
      page.value = 1;
      keyword.value = "";
      sourceFilter.value = "all";
      addOpen.value = false;
      createForm.resultCode = props.product?.success_code ?? 1000;
      void loadSamples();
    }
  },
  { immediate: true },
);

async function loadSamples(): Promise<void> {
  const target = props.product;
  if (!target) {
    return;
  }
  loading.value = true;
  try {
    const res = await fetchProductSamples(target.product_id);
    samples.value = res.items;
    const first = res.items[0];
    if (first && createForm.bodyText.trim() === "{\n  \n}") {
      createForm.bodyText = JSON.stringify(first.result_body, null, 2);
    }
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "读取样本失败", "error");
  } finally {
    loading.value = false;
  }
}

function fillFromFirstTemplate(): void {
  const first = samples.value[0];
  if (first) {
    createForm.resultCode = first.result_code;
    createForm.bodyText = JSON.stringify(first.result_body, null, 2);
    push("已填入首条样本作为编辑模板", "info");
  }
}

function formatCreateBody(): void {
  try {
    const parsed: unknown = JSON.parse(createForm.bodyText);
    createForm.bodyText = JSON.stringify(parsed, null, 2);
  } catch {
    push("请输入合法的 JSON 内容（字符串请加双引号）", "error");
  }
}

async function handleCreateSample(): Promise<void> {
  const target = props.product;
  if (!target) {
    return;
  }
  let parsedBody: unknown;
  try {
    parsedBody = JSON.parse(createForm.bodyText);
  } catch {
    push("样本内容须为合法 JSON（例如对象、数组或带双引号的字符串）", "error");
    return;
  }
  mutating.value = true;
  try {
    await createProductSample(target.product_id, {
      result_code: Number(createForm.resultCode),
      result_body: parsedBody,
    });
    addOpen.value = false;
    push("已新增自定义样本", "success");
    await loadSamples();
    emit("changed");
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "新增样本失败", "error");
  } finally {
    mutating.value = false;
  }
}

async function handleDeleteSample(sampleId: string): Promise<void> {
  const target = props.product;
  if (!target) {
    return;
  }
  mutating.value = true;
  try {
    await deleteProductSample(target.product_id, sampleId);
    push("已移除该条模拟样本", "info");
    await loadSamples();
    emit("changed");
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "删除样本失败", "error");
  } finally {
    mutating.value = false;
  }
}

async function handleResetSamples(): Promise<void> {
  const target = props.product;
  if (!target) {
    return;
  }
  mutating.value = true;
  try {
    await resetProductSamples(target.product_id);
    push("已恢复默认 500 条真实模拟样本", "success");
    await loadSamples();
    emit("changed");
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "恢复默认样本失败", "error");
  } finally {
    mutating.value = false;
  }
}

function sampleTitle(item: ProductSample): string {
  if (item.source === "builtin") {
    const num = Number(item.sample_id.replace("builtin:", "")) + 1;
    return `内置预设样本 #${num}`;
  }
  return `自定义样本 (${item.sample_id.replace("custom:", "").slice(0, 8)})`;
}
</script>

<template>
  <UiDialog
    :open="open"
    :title="product ? `${product.product_id} ${product.name} · 随机样本库` : '随机样本库'"
    description="上游路由调用此产品接口时，将从下方活跃样本池中均匀随机抽取一条返回；支持按条删除预设样本、新增自定义样本或一键恢复默认 500 条。"
    max-width="2xl"
    test-id="product-samples-dialog"
    @update:open="(v) => emit('update:open', v)"
  >
    <div v-if="product" class="space-y-4">
      <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50 px-3.5 py-2.5">
        <div class="flex flex-wrap items-center gap-2 text-xs">
          <UiBadge tone="info" test-id="samples-total-badge">
            活跃样本 {{ samples.length }} 条
          </UiBadge>
          <UiBadge tone="neutral">内置 {{ builtinCount }} 条</UiBadge>
          <UiBadge :tone="customCount > 0 ? 'success' : 'neutral'">
            自定义 {{ customCount }} 条
          </UiBadge>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <UiButton
            size="sm"
            variant="primary"
            test-id="sample-add-toggle"
            @click="addOpen = !addOpen"
          >
            {{ addOpen ? "收起新增" : "新增样本" }}
          </UiButton>
          <UiButton
            size="sm"
            variant="secondary"
            :loading="mutating"
            test-id="sample-reset-btn"
            @click="handleResetSamples"
          >
            恢复默认 500 条
          </UiButton>
          <UiButton size="sm" variant="secondary" :loading="loading" @click="loadSamples">
            刷新
          </UiButton>
        </div>
      </div>

      <form
        v-if="addOpen"
        data-testid="sample-create-form"
        class="space-y-3 rounded-xl border border-slate-300 bg-slate-50/90 p-4"
        @submit.prevent="handleCreateSample"
      >
        <div class="flex flex-wrap items-end justify-between gap-3">
          <div class="w-44">
            <UiInput
              :model-value="createForm.resultCode"
              type="number"
              :min="100"
              :max="99999"
              label="响应状态码 (resultCode)"
              test-id="sample-create-code"
              @update:model-value="(v) => (createForm.resultCode = Number(v))"
            />
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <UiButton size="sm" variant="secondary" @click="fillFromFirstTemplate">
              填入预设模板
            </UiButton>
            <UiButton size="sm" variant="secondary" @click="formatCreateBody">
              格式化 JSON
            </UiButton>
          </div>
        </div>

        <label class="block">
          <span class="mb-1.5 block text-xs font-medium text-slate-700">
            模拟返回内容 (resultBody JSON)
          </span>
          <textarea
            v-model="createForm.bodyText"
            rows="6"
            data-testid="sample-create-body"
            class="ui-textarea font-mono text-xs leading-relaxed"
          />
        </label>

        <div class="flex justify-end gap-2">
          <UiButton size="sm" variant="secondary" @click="addOpen = false">
            取消
          </UiButton>
          <UiButton
            type="submit"
            size="sm"
            variant="primary"
            :loading="mutating"
            test-id="sample-create-save"
          >
            保存新增样本
          </UiButton>
        </div>
      </form>

      <div class="grid gap-3 sm:grid-cols-2">
        <UiSelect
          v-model="sourceFilter"
          :options="sourceOptions"
          label="样本来源筛选"
          test-id="sample-source-select"
        />
        <UiInput
          v-model="keyword"
          type="search"
          label="内容搜索"
          placeholder="搜索车牌、车架号、姓名、企业名或字段值"
          test-id="sample-search-input"
        />
      </div>

      <div v-if="loading" class="py-10 text-center text-xs text-slate-500">
        正在加载样本数据…
      </div>

      <div
        v-else-if="filteredSamples.length === 0"
        class="rounded-lg border border-slate-200 bg-slate-50 py-10 text-center text-xs text-slate-500"
      >
        没有匹配的模拟样本
      </div>

      <div v-else class="space-y-3">
        <div
          v-for="item in pagedSamples"
          :key="item.sample_id"
          :data-testid="`sample-item-${item.sample_id}`"
          class="flex flex-col rounded-xl border border-slate-200 bg-white p-3.5 shadow-2xs"
        >
          <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-xs font-semibold text-slate-900">
                {{ sampleTitle(item) }}
              </span>
              <UiBadge :tone="item.source === 'custom' ? 'success' : 'neutral'">
                {{ item.source === "custom" ? "自定义" : "内置预设" }}
              </UiBadge>
              <UiBadge tone="info">resultCode: {{ item.result_code }}</UiBadge>
            </div>
          </div>

          <UiCodeBlock
            :code="JSON.stringify(item.result_body, null, 2)"
            label="resultBody 预览"
            language="json"
            max-height-class="max-h-44"
          />

          <div class="mt-auto flex justify-end pt-2.5">
            <UiButton
              size="sm"
              variant="danger"
              :disabled="mutating"
              :test-id="`sample-delete-${item.sample_id}`"
              @click="handleDeleteSample(item.sample_id)"
            >
              删除样本
            </UiButton>
          </div>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-3 text-xs text-slate-600">
          <span>
            共 {{ filteredSamples.length }} 条 · 第 {{ Math.min(page, totalPages) }} / {{ totalPages }} 页
          </span>
          <div class="flex items-center gap-2">
            <UiButton
              size="sm"
              variant="secondary"
              :disabled="page <= 1"
              @click="page = Math.max(1, page - 1)"
            >
              上一页
            </UiButton>
            <UiButton
              size="sm"
              variant="secondary"
              :disabled="page >= totalPages"
              @click="page = Math.min(totalPages, page + 1)"
            >
              下一页
            </UiButton>
          </div>
        </div>
      </div>
    </div>
  </UiDialog>
</template>
