<script setup lang="ts">
import { computed, ref } from "vue";

import { copyTextSafe } from "../../composables/useClipboard";
import { useToast } from "../../composables/useToast";
import UiButton from "./UiButton.vue";

const props = withDefaults(
  defineProps<{
    code: string;
    label?: string;
    language?: "auto" | "json" | "xml" | "bash" | "text";
    maxHeightClass?: string;
    copyTestId?: string;
    preTestId?: string;
  }>(),
  {
    label: undefined,
    language: "auto",
    maxHeightClass: "max-h-72",
    copyTestId: undefined,
    preTestId: undefined,
  },
);

const { push } = useToast();
const wrapLines = ref(true);
const copiedRecently = ref(false);
const preRef = ref<HTMLPreElement | null>(null);

function prettyXml(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed.startsWith("<") || trimmed.includes("\n")) {
    return raw;
  }
  const parts = trimmed.replace(/>\s*</g, ">\n<").split("\n");
  let indent = 0;
  const lines: string[] = [];
  for (const part of parts) {
    const line = part.trim();
    if (line.startsWith("</")) {
      indent = Math.max(0, indent - 1);
    }
    lines.push(`${"  ".repeat(indent)}${line}`);
    if (
      line.startsWith("<") &&
      !line.startsWith("</") &&
      !line.startsWith("<?") &&
      !line.endsWith("/>") &&
      !line.includes("</")
    ) {
      indent += 1;
    }
  }
  return lines.join("\n");
}

function prettyCurl(raw: string): string {
  const trimmed = raw.trim();
  if (trimmed.includes("\n") || !trimmed.startsWith("curl ")) {
    return raw;
  }
  return trimmed
    .replace(/\s+(-H\s+)/g, " \\\n  $1")
    .replace(/\s+(--data-urlencode\s+)/g, " \\\n  $1")
    .replace(/\s+(-d\s+)/g, " \\\n  $1")
    .replace(/\s+(-F\s+)/g, " \\\n  $1");
}

const formattedCode = computed(() => {
  const raw = props.code ?? "";
  const trimmed = raw.trim();
  if (!trimmed) {
    return "";
  }
  if (
    props.language === "json" ||
    (props.language === "auto" &&
      (trimmed.startsWith("{") || trimmed.startsWith("[")))
  ) {
    try {
      const parsed: unknown = JSON.parse(trimmed);
      return JSON.stringify(parsed, null, 2);
    } catch {
      return raw;
    }
  }
  if (
    props.language === "xml" ||
    (props.language === "auto" && trimmed.startsWith("<"))
  ) {
    return prettyXml(raw);
  }
  if (
    props.language === "bash" ||
    (props.language === "auto" && trimmed.startsWith("curl "))
  ) {
    return prettyCurl(raw);
  }
  return raw;
});

function handleSelectAll(): void {
  const el = preRef.value;
  if (!el || typeof window === "undefined") {
    return;
  }
  const selection = window.getSelection();
  if (!selection) {
    return;
  }
  const range = document.createRange();
  range.selectNodeContents(el);
  selection.removeAllRanges();
  selection.addRange(range);
}

async function handleCopy(): Promise<void> {
  const ok = await copyTextSafe(formattedCode.value);
  if (ok) {
    copiedRecently.value = true;
    push("已复制到剪贴板", "success");
    window.setTimeout(() => {
      copiedRecently.value = false;
    }, 1500);
  } else {
    handleSelectAll();
    push("已为你全选代码，请按 Ctrl+C 或 Cmd+C 复制", "info");
  }
}
</script>

<template>
  <div class="min-w-0 overflow-hidden rounded-lg border border-slate-800 bg-slate-950">
    <div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 bg-slate-900/90 px-3 py-1.5">
      <span class="text-xs font-medium text-slate-300">
        {{ label || "代码预览" }}
      </span>
      <div class="flex flex-wrap items-center gap-1.5">
        <UiButton
          size="sm"
          variant="secondary"
          @click="wrapLines = !wrapLines"
        >
          {{ wrapLines ? "自动换行" : "单行展示" }}
        </UiButton>
        <UiButton
          size="sm"
          variant="secondary"
          @click="handleSelectAll"
        >
          全选
        </UiButton>
        <UiButton
          size="sm"
          variant="primary"
          :test-id="copyTestId"
          @click="handleCopy"
        >
          {{ copiedRecently ? "已复制" : "复制" }}
        </UiButton>
      </div>
    </div>

    <pre
      ref="preRef"
      :data-testid="preTestId"
      class="w-full max-w-full cursor-text overflow-y-auto p-3.5 font-mono text-xs leading-relaxed text-slate-100 select-text selection:bg-sky-500/40 selection:text-white"
      :class="[
        maxHeightClass,
        wrapLines
          ? 'overflow-x-hidden whitespace-pre-wrap break-words [overflow-wrap:anywhere]'
          : 'overflow-x-auto whitespace-pre',
      ]"
    >{{ formattedCode }}</pre>
  </div>
</template>
