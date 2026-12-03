<script setup lang="ts">
import {
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from "reka-ui";

withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    description?: string;
    maxWidth?: "md" | "lg" | "xl" | "2xl";
    testId?: string;
  }>(),
  {
    description: undefined,
    maxWidth: "lg",
    testId: undefined,
  },
);

const emit = defineEmits<{
  "update:open": [value: boolean];
}>();

function onOpenChange(next: boolean): void {
  emit("update:open", next);
}
</script>

<template>
  <DialogRoot :open="open" @update:open="onOpenChange">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-40 bg-slate-900/45 backdrop-blur-[1px]" />
      <DialogContent
        :data-testid="testId"
        class="fixed top-1/2 left-1/2 z-50 max-h-[88vh] w-[calc(100vw-1.5rem)] -translate-x-1/2 -translate-y-1/2 overflow-x-hidden overflow-y-auto rounded-xl border border-slate-300 bg-white p-5 shadow-xl focus:outline-none sm:p-6"
        :class="
          maxWidth === 'md'
            ? 'max-w-md'
            : maxWidth === 'xl'
              ? 'max-w-3xl'
              : maxWidth === '2xl'
                ? 'max-w-5xl'
                : 'max-w-xl'
        "
      >
        <div class="mb-4 flex items-start justify-between gap-4">
          <div class="min-w-0">
            <DialogTitle class="text-base font-semibold text-slate-900">
              {{ title }}
            </DialogTitle>
            <DialogDescription
              v-if="description"
              class="mt-1 text-xs text-slate-500"
            >
              {{ description }}
            </DialogDescription>
          </div>
          <DialogClose
            class="inline-flex shrink-0 cursor-pointer items-center justify-center rounded-lg border border-slate-200 bg-slate-50 p-1.5 text-slate-500 transition-all duration-150 hover:border-slate-300 hover:bg-slate-100 hover:text-slate-900 active:scale-95"
            aria-label="关闭"
          >
            <svg class="h-4 w-4" viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
              <path
                d="M6.28 5.22a.75.75 0 00-1.06 1.06L8.94 10l-3.72 3.72a.75.75 0 101.06 1.06L10 11.06l3.72 3.72a.75.75 0 101.06-1.06L11.06 10l3.72-3.72a.75.75 0 00-1.06-1.06L10 8.94 6.28 5.22z"
              />
            </svg>
          </DialogClose>
        </div>
        <slot />
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
