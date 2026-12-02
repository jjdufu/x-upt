<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";

import type { LatencyPolicy, MethodStatus } from "../api/types";
import UiBadge from "./ui/UiBadge.vue";
import UiButton from "./ui/UiButton.vue";
import UiCard from "./ui/UiCard.vue";
import UiInput from "./ui/UiInput.vue";
import UiSwitch from "./ui/UiSwitch.vue";

const props = withDefaults(
  defineProps<{
    item: MethodStatus;
    busy?: boolean;
  }>(),
  {
    busy: false,
  },
);

const emit = defineEmits<{
  toggle: [method: MethodStatus, next: boolean];
  gotoImport: [method: MethodStatus];
  saveLatency: [method: MethodStatus, latency: LatencyPolicy];
}>();

const latencyOpen = ref(false);
const latencyDraft = reactive<LatencyPolicy>({
  enabled: props.item.latency.enabled,
  min_ms: props.item.latency.min_ms,
  max_ms: props.item.latency.max_ms,
});

watch(
  () => props.item.latency,
  (next) => {
    latencyDraft.enabled = next.enabled;
    latencyDraft.min_ms = next.min_ms;
    latencyDraft.max_ms = next.max_ms;
  },
  { deep: true },
);

const switchDisabled = computed(
  () => props.busy || (!props.item.enabled && !props.item.can_enable),
);

const statusText = computed(() => {
  if (props.item.enabled) {
    return "运行中";
  }
  if (!props.item.can_enable) {
    return "未就绪";
  }
  return "已停用";
});

const statusTone = computed(() => {
  if (props.item.enabled) {
    return "success" as const;
  }
  if (!props.item.can_enable) {
    return "warning" as const;
  }
  return "neutral" as const;
});

const latencyBadgeText = computed(() =>
  props.item.latency.enabled
    ? `独立 ${props.item.latency.min_ms}–${props.item.latency.max_ms} ms`
    : "全局时延",
);

function handleSwitch(next: boolean): void {
  if (switchDisabled.value) {
    return;
  }
  emit("toggle", props.item, next);
}

function submitLatency(): void {
  emit("saveLatency", props.item, {
    enabled: latencyDraft.enabled,
    min_ms: Number(latencyDraft.min_ms),
    max_ms: Number(latencyDraft.max_ms),
  });
}
</script>

<template>
  <UiCard :test-id="`method-card-${item.method}`" padding="sm">
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <div class="flex flex-wrap items-center gap-2">
          <h3 class="text-sm font-semibold text-slate-900">
            {{ item.label }}
          </h3>
          <UiBadge :tone="statusTone" :test-id="`method-badge-${item.method}`">
            {{ statusText }}
          </UiBadge>
          <UiBadge
            :tone="item.latency.enabled ? 'info' : 'neutral'"
            :test-id="`method-latency-badge-${item.method}`"
          >
            {{ latencyBadgeText }}
          </UiBadge>
        </div>
        <p class="mt-1 font-mono text-xs text-slate-500">
          {{ item.method }}
        </p>
      </div>

      <UiSwitch
        :model-value="item.enabled"
        :disabled="switchDisabled"
        :test-id="`method-switch-${item.method}`"
        :aria-label="item.label"
        @update:model-value="handleSwitch"
      />
    </div>

    <div
      v-if="!item.enabled && item.missing_preconditions.length > 0"
      :data-testid="`method-missing-${item.method}`"
      class="mt-3 rounded-lg border border-amber-200 bg-amber-50/70 px-3 py-2 text-xs text-amber-900"
    >
      <ul class="space-y-1">
        <li v-for="(reason, idx) in item.missing_preconditions" :key="idx">
          {{ reason }}
        </li>
      </ul>
      <div class="mt-2 flex items-center gap-3">
        <button
          type="button"
          :data-testid="`method-goto-import-${item.method}`"
          class="font-medium text-amber-900 underline underline-offset-2 hover:text-slate-900"
          @click="emit('gotoImport', item)"
        >
          去导入
        </button>
      </div>
    </div>

    <div class="mt-3 flex items-center justify-end border-t border-slate-100 pt-2">
      <UiButton
        size="sm"
        variant="ghost"
        :test-id="`method-latency-btn-${item.method}`"
        @click="latencyOpen = !latencyOpen"
      >
        {{ latencyOpen ? "收起时延" : "随机时延" }}
      </UiButton>
    </div>

    <form
      v-if="latencyOpen"
      :data-testid="`method-latency-panel-${item.method}`"
      class="mt-2 space-y-2.5 rounded-lg border border-slate-200 bg-slate-50/70 p-2.5"
      @submit.prevent="submitLatency"
    >
      <label class="flex items-center justify-between gap-2 text-xs font-medium text-slate-700">
        <span>启用独立随机时延</span>
        <UiSwitch
          v-model="latencyDraft.enabled"
          :test-id="`method-latency-enabled-${item.method}`"
          aria-label="启用独立随机时延"
        />
      </label>
      <div class="grid grid-cols-2 gap-2">
        <UiInput
          :model-value="latencyDraft.min_ms"
          type="number"
          :min="0"
          :max="60000"
          label="最小 (ms)"
          :test-id="`method-latency-min-${item.method}`"
          @update:model-value="(v) => (latencyDraft.min_ms = Number(v))"
        />
        <UiInput
          :model-value="latencyDraft.max_ms"
          type="number"
          :min="0"
          :max="60000"
          label="最大 (ms)"
          :test-id="`method-latency-max-${item.method}`"
          @update:model-value="(v) => (latencyDraft.max_ms = Number(v))"
        />
      </div>
      <div class="flex justify-end">
        <UiButton
          type="submit"
          size="sm"
          variant="primary"
          :loading="busy"
          :test-id="`method-latency-save-${item.method}`"
        >
          保存时延
        </UiButton>
      </div>
    </form>
  </UiCard>
</template>
