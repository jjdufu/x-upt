<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";

import {
  ALL_CONTRACTS,
  contractDownloadUrl,
  fetchContractBytes,
  fetchContractText,
} from "../api/docs";
import { ApiRequestError } from "../api/http";
import type { ContractName } from "../api/types";
import UiBadge from "../components/ui/UiBadge.vue";
import UiButton from "../components/ui/UiButton.vue";
import UiCard from "../components/ui/UiCard.vue";
import UiCodeBlock from "../components/ui/UiCodeBlock.vue";
import { useToast } from "../composables/useToast";

const { push } = useToast();

const selectedName = ref<ContractName>("grpc.proto");
const loading = ref(false);
const previewText = ref("");
const binaryByteLength = ref(0);

const selectedMeta = computed(
  () =>
    ALL_CONTRACTS.find((c) => c.name === selectedName.value) ??
    ALL_CONTRACTS[0]!,
);

const previewLanguage = computed(() => {
  if (selectedName.value.endsWith(".json")) {
    return "json" as const;
  }
  if (selectedName.value.endsWith(".wsdl")) {
    return "xml" as const;
  }
  return "text" as const;
});

async function loadContract(): Promise<void> {
  const current = selectedMeta.value;
  loading.value = true;
  previewText.value = "";
  binaryByteLength.value = 0;
  try {
    if (current.binary) {
      const bytes = await fetchContractBytes(current.name);
      binaryByteLength.value = bytes.byteLength;
    } else {
      previewText.value = await fetchContractText(current.name);
    }
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "契约读取失败", "error");
  } finally {
    loading.value = false;
  }
}

watch(selectedName, () => {
  void loadContract();
});

onMounted(() => {
  void loadContract();
});
</script>

<template>
  <div class="grid min-w-0 items-start gap-5 lg:grid-cols-[310px_minmax(0,1fr)]">
    <aside class="min-w-0 space-y-2">
      <div
        v-for="c in ALL_CONTRACTS"
        :key="c.name"
        class="flex min-w-0 items-center justify-between gap-2 rounded-xl border p-2.5 text-xs transition-all duration-150"
        :class="
          selectedName === c.name
            ? 'border-slate-900 bg-slate-900 text-white shadow-xs'
            : 'border-slate-200 bg-white text-slate-800 hover:border-slate-300 hover:bg-slate-50'
        "
      >
        <button
          type="button"
          :data-testid="`contract-select-${c.name}`"
          class="min-w-0 flex-1 cursor-pointer text-left select-none active:scale-[0.99]"
          @click="selectedName = c.name"
        >
          <div class="truncate font-semibold">{{ c.label }}</div>
          <div
            class="mt-0.5 truncate font-mono text-[11px]"
            :class="selectedName === c.name ? 'text-slate-300' : 'text-slate-500'"
          >
            {{ c.name }} · {{ c.filename }}
          </div>
        </button>

        <a
          :href="contractDownloadUrl(c.name)"
          :download="c.filename"
          :data-testid="`contract-download-${c.name}`"
          class="inline-flex shrink-0 cursor-pointer items-center justify-center rounded-lg border px-2.5 py-1.5 text-xs font-medium shadow-2xs transition-all duration-150 select-none hover:-translate-y-[0.5px] active:translate-y-[0.5px] active:scale-[0.97]"
          :class="
            selectedName === c.name
              ? 'border-white bg-white text-slate-900 hover:bg-slate-100'
              : 'border-slate-300 bg-white text-slate-700 hover:border-slate-400 hover:bg-slate-100'
          "
        >
          下载
        </a>
      </div>
    </aside>

    <UiCard :title="selectedMeta.label">
      <template #actions>
        <UiBadge tone="neutral">{{ selectedMeta.filename }}</UiBadge>
        <UiButton size="sm" variant="secondary" :loading="loading" @click="loadContract">
          刷新
        </UiButton>
      </template>

      <div v-if="loading" class="py-10 text-center text-sm text-slate-500">
        正在加载契约内容…
      </div>

      <div
        v-else-if="selectedMeta.binary"
        data-testid="contract-binary-summary"
        class="flex flex-1 flex-col items-center justify-center gap-3 rounded-lg border border-slate-200 bg-slate-50 px-4 py-12 text-center"
      >
        <UiBadge tone="info">文件大小 {{ binaryByteLength }} 字节</UiBadge>
        <p class="text-xs text-slate-600">
          {{ selectedMeta.filename }} · 编译期生成的 gRPC 二进制描述符集（可直接用于 grpcurl 加载）
        </p>
        <a
          :href="contractDownloadUrl(selectedMeta.name)"
          :download="selectedMeta.filename"
          class="inline-flex items-center rounded-lg border border-slate-900 bg-slate-900 px-3.5 py-2 text-xs font-medium text-white shadow-2xs transition-all duration-150 hover:-translate-y-[0.5px] hover:bg-slate-800 active:scale-[0.97]"
        >
          下载二进制契约
        </a>
      </div>

      <UiCodeBlock
        v-else
        :code="previewText"
        :label="`${selectedMeta.filename} 源码预览`"
        :language="previewLanguage"
        max-height-class="max-h-[68vh]"
        copy-test-id="contract-copy-btn"
        pre-test-id="contract-preview"
      />
    </UiCard>
  </div>
</template>
