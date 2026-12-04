<script setup lang="ts">
withDefaults(
  defineProps<{
    modelValue: string | number;
    type?: "text" | "number" | "password" | "search";
    label?: string;
    placeholder?: string;
    disabled?: boolean;
    min?: number;
    max?: number;
    testId?: string;
  }>(),
  {
    type: "text",
    label: undefined,
    placeholder: undefined,
    disabled: false,
    min: undefined,
    max: undefined,
    testId: undefined,
  },
);

const emit = defineEmits<{
  "update:modelValue": [value: string];
}>();

function onInput(event: Event): void {
  const target = event.target;
  if (target instanceof HTMLInputElement) {
    emit("update:modelValue", target.value);
  }
}
</script>

<template>
  <label class="block min-w-0">
    <span v-if="label" class="mb-1.5 block text-xs font-medium text-slate-700">
      {{ label }}
    </span>
    <input
      :type="type"
      :value="modelValue"
      :placeholder="placeholder"
      :disabled="disabled"
      :min="min"
      :max="max"
      :data-testid="testId"
      autocomplete="off"
      :autocapitalize="type === 'password' ? 'off' : undefined"
      :autocorrect="type === 'password' ? 'off' : undefined"
      :spellcheck="type === 'password' ? false : undefined"
      :data-lpignore="type === 'password' ? 'true' : undefined"
      :data-1p-ignore="type === 'password' ? 'true' : undefined"
      :data-bwignore="type === 'password' ? 'true' : undefined"
      :data-form-type="type === 'password' ? 'other' : undefined"
      class="block w-full rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-sm text-slate-900 shadow-2xs transition-all duration-150 placeholder:text-slate-400 hover:border-slate-400 hover:bg-slate-50/40 focus:border-slate-900 focus:bg-white focus:ring-2 focus:ring-slate-900/12 focus:outline-none disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-400"
      @input="onInput"
    />
  </label>
</template>
