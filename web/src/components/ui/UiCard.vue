<script setup lang="ts">
withDefaults(
  defineProps<{
    title?: string;
    testId?: string;
    padding?: "sm" | "md";
    fullHeight?: boolean;
  }>(),
  {
    title: undefined,
    testId: undefined,
    padding: "md",
    fullHeight: false,
  },
);
</script>

<template>
  <section
    :data-testid="testId"
    class="flex min-w-0 flex-col rounded-xl border border-slate-200 bg-white shadow-2xs transition-colors duration-150 hover:border-slate-300"
    :class="[
      padding === 'sm' ? 'p-4' : 'p-5',
      fullHeight ? 'h-full' : '',
    ]"
  >
    <header
      v-if="title || $slots.actions"
      class="flex flex-wrap items-center justify-between gap-3"
      :class="padding === 'sm' ? 'mb-3' : 'mb-4'"
    >
      <h2 v-if="title" class="text-sm font-semibold text-slate-900">
        {{ title }}
      </h2>
      <div v-if="$slots.actions" class="flex flex-wrap items-center gap-2">
        <slot name="actions" />
      </div>
    </header>
    <div class="flex min-w-0 flex-col" :class="fullHeight ? 'flex-1' : ''">
      <slot />
    </div>
  </section>
</template>
