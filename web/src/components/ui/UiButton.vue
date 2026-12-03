<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: "primary" | "secondary" | "danger" | "ghost";
    size?: "sm" | "md";
    type?: "button" | "submit";
    disabled?: boolean;
    loading?: boolean;
    testId?: string;
  }>(),
  {
    variant: "secondary",
    size: "md",
    type: "button",
    disabled: false,
    loading: false,
    testId: undefined,
  },
);

const emit = defineEmits<{
  click: [event: MouseEvent];
}>();

function handleClick(event: MouseEvent): void {
  emit("click", event);
}
</script>

<template>
  <button
    :type="type"
    :disabled="disabled || loading"
    :data-testid="testId"
    class="inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 rounded-lg border font-medium shadow-2xs transition-all duration-150 ease-out select-none hover:-translate-y-[0.5px] hover:shadow-xs focus-visible:ring-2 focus-visible:ring-slate-900/20 focus-visible:outline-none active:translate-y-[0.5px] active:scale-[0.97] active:shadow-none disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50"
    :class="[
      size === 'sm' ? 'px-2.5 py-1.5 text-xs' : 'px-3.5 py-2 text-sm',
      variant === 'primary'
        ? 'border-slate-900 bg-slate-900 text-white hover:border-slate-700 hover:bg-slate-800 active:bg-slate-950'
        : variant === 'danger'
          ? 'border-rose-300 bg-rose-50 text-rose-700 hover:border-rose-400 hover:bg-rose-100 hover:text-rose-800 active:bg-rose-200/80'
          : variant === 'ghost'
            ? 'border-slate-200 bg-slate-50/80 text-slate-700 hover:border-slate-300 hover:bg-slate-100 hover:text-slate-900 active:bg-slate-200/80'
            : 'border-slate-300 bg-white text-slate-700 hover:border-slate-400 hover:bg-slate-100 hover:text-slate-900 active:bg-slate-200/80',
    ]"
    @click="handleClick"
  >
    <svg
      v-if="loading"
      class="h-3.5 w-3.5 animate-spin"
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden="true"
    >
      <circle
        class="opacity-25"
        cx="12"
        cy="12"
        r="10"
        stroke="currentColor"
        stroke-width="3"
      />
      <path
        class="opacity-75"
        fill="currentColor"
        d="M4 12a8 8 0 018-8v3a5 5 0 00-5 5H4z"
      />
    </svg>
    <slot />
  </button>
</template>
