<script setup lang="ts">
import { SwitchRoot, SwitchThumb } from "reka-ui";

withDefaults(
  defineProps<{
    modelValue: boolean;
    disabled?: boolean;
    testId?: string;
    ariaLabel?: string;
  }>(),
  {
    disabled: false,
    testId: undefined,
    ariaLabel: undefined,
  },
);

const emit = defineEmits<{
  "update:modelValue": [value: boolean];
}>();

function onUpdate(next: boolean): void {
  emit("update:modelValue", next);
}
</script>

<template>
  <SwitchRoot
    :model-value="modelValue"
    :disabled="disabled"
    :data-testid="testId"
    :aria-label="ariaLabel"
    class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border transition-all duration-150 hover:ring-2 hover:ring-slate-900/10 focus-visible:ring-2 focus-visible:ring-slate-900/20 focus-visible:outline-none active:scale-95 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-45"
    :class="
      modelValue
        ? 'border-emerald-700 bg-emerald-600 hover:bg-emerald-500'
        : 'border-slate-400/70 bg-slate-300 hover:bg-slate-400/80'
    "
    @update:model-value="onUpdate"
  >
    <SwitchThumb
      class="pointer-events-none block h-5 w-5 rounded-full bg-white shadow-sm transition-transform duration-150"
      :class="modelValue ? 'translate-x-5' : 'translate-x-0.5'"
    />
  </SwitchRoot>
</template>
