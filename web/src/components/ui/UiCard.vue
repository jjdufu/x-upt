<script setup lang="ts">
withDefaults(
  defineProps<{
    title?: string;
    testId?: string;
    padding?: "sm" | "md";
  }>(),
  {
    title: undefined,
    testId: undefined,
    padding: "md",
  },
);
</script>

<template>
  <section
    :data-testid="testId"
    class="flex h-full min-w-0 flex-col rounded-xl border border-slate-200 bg-white shadow-2xs transition-colors duration-150 hover:border-slate-300"
    :class="padding === 'sm' ? 'p-4' : 'p-5'"
  >
    <header
      v-if="title || $slots.actions"
      class="mb-4 flex flex-wrap items-center justify-between gap-3"
    >
      <h2 v-if="title" class="text-sm font-semibold text-slate-900">
        {{ title }}
      </h2>
      <div v-if="$slots.actions" class="flex flex-wrap items-center gap-2">
        <slot name="actions" />
      </div>
    </header>
    <div class="flex min-w-0 flex-1 flex-col">
      <slot />
    </div>
  </section>
</template>
