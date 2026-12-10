<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref, watch } from "vue";

import { ApiRequestError } from "../api/http";
import { fetchJobs, fetchRecentLogs } from "../api/logs";
import { fetchSettings, updateSettings } from "../api/status";
import type { AccessLogEntry, GlobalSettings, JobEntry } from "../api/types";
import UiBadge from "../components/ui/UiBadge.vue";
import UiButton from "../components/ui/UiButton.vue";
import UiCard from "../components/ui/UiCard.vue";
import UiCodeBlock from "../components/ui/UiCodeBlock.vue";
import UiDialog from "../components/ui/UiDialog.vue";
import UiInput from "../components/ui/UiInput.vue";
import UiSelect from "../components/ui/UiSelect.vue";
import UiSwitch from "../components/ui/UiSwitch.vue";
import UiTabs from "../components/ui/UiTabs.vue";
import { isWindowFocused } from "../composables/activity";
import { useToast } from "../composables/useToast";

const { push } = useToast();

const frontFilterOptions = [
  { value: "", label: "全部接入面" },
  { value: "oauth_gateway", label: "oauth_gateway" },
  { value: "sign_gateway", label: "sign_gateway" },
  { value: "rest", label: "rest" },
  { value: "jsonrpc", label: "jsonrpc" },
  { value: "graphql", label: "graphql" },
  { value: "grpc", label: "grpc" },
  { value: "soap", label: "soap" },
  { value: "ws", label: "ws" },
  { value: "job", label: "job" },
  { value: "envelope_token_plain", label: "envelope_token_plain" },
  { value: "envelope_token_crypt", label: "envelope_token_crypt" },
  { value: "envelope_sign_plain", label: "envelope_sign_plain" },
  { value: "envelope_sign_crypt", label: "envelope_sign_crypt" },
  { value: "envelope_cred_plain", label: "envelope_cred_plain" },
  { value: "envelope_cred_crypt", label: "envelope_cred_crypt" },
] as const;

const methodFilterOptions = [
  { value: "", label: "全部请求方法" },
  { value: "GET", label: "GET" },
  { value: "POST", label: "POST" },
  { value: "HEAD", label: "HEAD" },
  { value: "gRPC", label: "gRPC" },
  { value: "WS", label: "WebSocket" },
] as const;

const subTabs = [
  { value: "logs", label: "请求流水", testId: "tab-access-logs" },
  { value: "jobs", label: "异步任务", testId: "tab-jobs" },
] as const;

const activeSubTab = ref("logs");
const loading = ref(false);
const autoRefresh = ref(false);
const filters = reactive({
  keyword: "",
  front: "",
  method: "",
  status: "",
  request_id: "",
});
const jobKeyword = ref("");

const logs = ref<AccessLogEntry[]>([]);
const jobs = ref<JobEntry[]>([]);
const selectedLog = ref<AccessLogEntry | null>(null);
const detailOpen = ref(false);
const logPolicyOpen = ref(false);
const logPolicySaving = ref(false);
const logPolicyCached = ref<GlobalSettings | null>(null);
const logPolicyForm = reactive({
  log_rotate_hours: 1,
  log_retain_hours: 3,
});

let pollTimer: number | null = null;

const filteredJobs = computed(() => {
  const kw = jobKeyword.value.trim().toLowerCase();
  if (!kw) {
    return jobs.value;
  }
  return jobs.value.filter(
    (j) =>
      j.job_id.toLowerCase().includes(kw) ||
      j.client_id.toLowerCase().includes(kw) ||
      j.method.toLowerCase().includes(kw) ||
      j.status.toLowerCase().includes(kw) ||
      (j.error ?? "").toLowerCase().includes(kw),
  );
});

function stopPolling(): void {
  if (pollTimer !== null) {
    window.clearInterval(pollTimer);
    pollTimer = null;
  }
}

function startPolling(): void {
  stopPolling();
  pollTimer = window.setInterval(() => {
    if (!isWindowFocused.value) return;
    void fetchCurrent(true);
  }, 3000);
}

watch(autoRefresh, (enabled) => {
  if (enabled) {
    startPolling();
  } else {
    stopPolling();
  }
});

watch(isWindowFocused, (focused) => {
  if (focused && autoRefresh.value) {
    void fetchCurrent(true);
  }
});

async function fetchCurrent(background: boolean): Promise<void> {
  if (!background) {
    loading.value = true;
  }
  try {
    if (activeSubTab.value === "jobs") {
      const res = await fetchJobs();
      jobs.value = res.items;
    } else {
      const res = await fetchRecentLogs({
        keyword: filters.keyword,
        front: filters.front,
        method: filters.method,
        status: filters.status,
        request_id: filters.request_id,
        limit: 150,
      });
      logs.value = res.items;
    }
  } catch (err) {
    if (!background) {
      push(err instanceof ApiRequestError ? err.message : "日志读取失败", "error");
    }
  } finally {
    if (!background) {
      loading.value = false;
    }
  }
}

async function refreshCurrent(): Promise<void> {
  await fetchCurrent(false);
}

function resetFilters(): void {
  filters.keyword = "";
  filters.front = "";
  filters.method = "";
  filters.status = "";
  filters.request_id = "";
  void refreshCurrent();
}

watch(activeSubTab, () => {
  void refreshCurrent();
});

function openDetail(entry: AccessLogEntry): void {
  selectedLog.value = entry;
  detailOpen.value = true;
}

async function openLogPolicy(): Promise<void> {
  try {
    const current = await fetchSettings();
    logPolicyCached.value = current;
    logPolicyForm.log_rotate_hours = current.log_rotate_hours;
    logPolicyForm.log_retain_hours = current.log_retain_hours;
    logPolicyOpen.value = true;
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "读取设置失败", "error");
  }
}

async function saveLogPolicy(): Promise<void> {
  if (!logPolicyCached.value) {
    return;
  }
  logPolicySaving.value = true;
  try {
    const updated = await updateSettings({
      ...logPolicyCached.value,
      log_rotate_hours: Number(logPolicyForm.log_rotate_hours),
      log_retain_hours: Number(logPolicyForm.log_retain_hours),
    });
    logPolicyCached.value = updated;
    logPolicyOpen.value = false;
    push("日志策略已保存", "success");
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "保存失败", "error");
  } finally {
    logPolicySaving.value = false;
  }
}

function formatPayload(payload: unknown): string {
  if (payload === undefined || payload === null) {
    return "{}";
  }
  if (typeof payload === "string") {
    return payload;
  }
  return JSON.stringify(payload, null, 2);
}

function jobStatusLabel(status: string): string {
  if (status === "succeeded") {
    return "已完成";
  }
  if (status === "failed") {
    return "执行失败";
  }
  if (status === "pending" || status === "running") {
    return "处理中";
  }
  return status;
}

onMounted(() => {
  void refreshCurrent();
});

onUnmounted(() => {
  stopPolling();
});
</script>

<template>
  <div class="min-w-0 space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <UiTabs
        v-model="activeSubTab"
        :items="subTabs"
      />

      <div class="flex flex-wrap items-center gap-3">
        <label class="flex cursor-pointer items-center gap-2 text-xs font-medium text-slate-700">
          <UiSwitch
            v-model="autoRefresh"
            test-id="logs-auto-refresh"
            aria-label="自动刷新"
          />
          <span>每 3 秒自动刷新</span>
        </label>
        <UiButton
          size="sm"
          variant="secondary"
          test-id="logs-policy-btn"
          @click="openLogPolicy"
        >
          日志策略
        </UiButton>
        <UiButton
          size="sm"
          variant="secondary"
          :loading="loading"
          test-id="logs-refresh-btn"
          @click="refreshCurrent"
        >
          刷新
        </UiButton>
      </div>
    </div>

    <UiCard v-if="activeSubTab === 'logs'" title="最近请求流水">
      <form class="mb-4 space-y-3 rounded-lg border border-slate-200 bg-slate-50/70 p-3.5" @submit.prevent="refreshCurrent">
        <div class="grid gap-3 md:grid-cols-2 lg:grid-cols-5">
          <div class="lg:col-span-2">
            <UiInput
              v-model="filters.keyword"
              type="search"
              label="全文关键词搜索"
              placeholder="搜索路径、产品编号、客户端、来源 IP 或报文内容"
              test-id="logs-keyword-input"
            />
          </div>
          <UiSelect
            v-model="filters.front"
            :options="frontFilterOptions"
            label="接入面"
            test-id="logs-front-select"
            @update:model-value="refreshCurrent"
          />
          <UiSelect
            v-model="filters.method"
            :options="methodFilterOptions"
            label="请求方法"
            test-id="logs-method-select"
            @update:model-value="refreshCurrent"
          />
          <UiInput
            v-model="filters.status"
            label="状态码"
            placeholder="例如 200 或 4"
            test-id="logs-status-input"
          />
        </div>

        <div class="flex flex-wrap items-end justify-between gap-3">
          <div class="w-full sm:w-72">
            <UiInput
              v-model="filters.request_id"
              label="请求流水号"
              placeholder="输入精确或部分流水号"
              test-id="logs-reqid-input"
            />
          </div>
          <div class="ml-auto flex items-center gap-2">
            <UiButton
              size="sm"
              variant="secondary"
              test-id="logs-reset-btn"
              @click="resetFilters"
            >
              清空条件
            </UiButton>
            <UiButton
              type="submit"
              size="sm"
              variant="primary"
              :loading="loading"
              test-id="logs-search-btn"
            >
              搜索日志
            </UiButton>
          </div>
        </div>
      </form>

      <div v-if="logs.length === 0" class="py-10 text-center text-sm text-slate-500">
        暂无匹配的调用流水记录
      </div>

      <div v-else class="min-w-0">
        <div class="space-y-2.5 md:hidden">
          <div
            v-for="(item, idx) in logs"
            :key="`m-${item.request_id}-${idx}`"
            class="flex flex-col rounded-lg border border-slate-200 bg-white p-3 text-xs"
          >
            <div class="flex flex-wrap items-center justify-between gap-2">
              <span class="font-mono font-semibold text-slate-900">
                {{ item.method }} {{ item.rpc || item.path }}
              </span>
              <UiBadge :tone="item.status < 400 ? 'success' : 'danger'">
                状态 {{ item.status }}
              </UiBadge>
            </div>
            <p class="mt-1 break-all font-mono text-[11px] text-slate-500">
              {{ item.front }}:{{ item.port }} · {{ item.duration }} ms · {{ item.request_id }}
            </p>
            <div class="mt-auto flex justify-end pt-2">
              <UiButton size="sm" variant="secondary" @click="openDetail(item)">
                查看详情
              </UiButton>
            </div>
          </div>
        </div>

        <div class="hidden min-w-0 md:block">
          <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
            <thead class="bg-slate-50 text-slate-600">
              <tr>
                <th class="w-44 px-2.5 py-2 font-medium">时间</th>
                <th class="w-36 px-2.5 py-2 font-medium">流水号</th>
                <th class="w-44 px-2.5 py-2 font-medium">接入面</th>
                <th class="px-2.5 py-2 font-medium">路径 / 业务标识</th>
                <th class="w-28 px-2.5 py-2 font-medium">鉴权</th>
                <th class="w-20 px-2.5 py-2 font-medium">状态</th>
                <th class="w-24 px-2.5 py-2 font-medium">耗时</th>
                <th class="w-24 px-2.5 py-2 text-right font-medium">操作</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-for="(item, idx) in logs" :key="`${item.request_id}-${idx}`">
                <td class="truncate px-2.5 py-2 font-mono text-slate-500" :title="item.ts">
                  {{ item.ts }}
                </td>
                <td class="truncate px-2.5 py-2 font-mono text-slate-800" :title="item.request_id">
                  {{ item.request_id }}
                </td>
                <td class="truncate px-2.5 py-2 font-mono text-slate-700">
                  {{ item.front }}:{{ item.port }}
                </td>
                <td class="truncate px-2.5 py-2 font-mono text-slate-700" :title="`${item.method} ${item.path}`">
                  {{ item.method }} {{ item.rpc || item.path }}
                </td>
                <td class="truncate px-2.5 py-2 font-mono text-slate-500">
                  {{ item.auth || "-" }}
                </td>
                <td class="px-2.5 py-2">
                  <UiBadge :tone="item.status < 400 ? 'success' : 'danger'">
                    {{ item.status }}
                  </UiBadge>
                </td>
                <td class="px-2.5 py-2 font-mono text-slate-600">
                  {{ item.duration }} ms
                </td>
                <td class="px-2.5 py-2 text-right">
                  <UiButton size="sm" variant="secondary" @click="openDetail(item)">
                    详情
                  </UiButton>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </UiCard>

    <UiCard v-else title="异步任务队列">
      <div class="mb-4 max-w-md">
        <UiInput
          v-model="jobKeyword"
          type="search"
          label="搜索异步任务"
          placeholder="输入任务编号、客户端或业务方法"
          test-id="jobs-keyword-input"
        />
      </div>

      <div v-if="filteredJobs.length === 0" class="py-10 text-center text-sm text-slate-500">
        暂无匹配的异步任务记录
      </div>

      <div v-else class="min-w-0">
        <div class="space-y-2 md:hidden">
          <div
            v-for="j in filteredJobs"
            :key="`m-${j.job_id}`"
            class="rounded-lg border border-slate-200 bg-white p-3 text-xs"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="truncate font-mono font-semibold text-slate-900">{{ j.job_id }}</span>
              <UiBadge
                :tone="
                  j.status === 'succeeded'
                    ? 'success'
                    : j.status === 'failed'
                      ? 'danger'
                      : 'info'
                "
              >
                {{ jobStatusLabel(j.status) }}
              </UiBadge>
            </div>
            <p class="mt-1 break-all font-mono text-slate-600">
              {{ j.client_id }} · {{ j.method }}
            </p>
            <p v-if="j.error" class="mt-1 text-rose-600">{{ j.error }}</p>
          </div>
        </div>

        <div class="hidden min-w-0 md:block">
          <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
            <thead class="bg-slate-50 text-slate-600">
              <tr>
                <th class="w-56 px-3 py-2 font-medium">任务编号</th>
                <th class="w-36 px-3 py-2 font-medium">客户端标识</th>
                <th class="w-48 px-3 py-2 font-medium">业务方法</th>
                <th class="w-28 px-3 py-2 font-medium">任务状态</th>
                <th class="px-3 py-2 font-medium">失败原因</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-for="j in filteredJobs" :key="j.job_id">
                <td class="truncate px-3 py-2 font-mono text-slate-900">{{ j.job_id }}</td>
                <td class="truncate px-3 py-2 font-mono text-slate-700">{{ j.client_id }}</td>
                <td class="truncate px-3 py-2 font-mono text-slate-700">{{ j.method }}</td>
                <td class="px-3 py-2">
                  <UiBadge
                    :tone="
                      j.status === 'succeeded'
                        ? 'success'
                        : j.status === 'failed'
                          ? 'danger'
                          : 'info'
                    "
                  >
                    {{ jobStatusLabel(j.status) }}
                  </UiBadge>
                </td>
                <td class="break-words px-3 py-2 text-rose-600">{{ j.error || "-" }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </UiCard>

    <UiDialog
      v-model:open="detailOpen"
      :title="selectedLog ? `调用流水详情 · ${selectedLog.request_id}` : '调用流水详情'"
      max-width="xl"
    >
      <div v-if="selectedLog" class="min-w-0 space-y-3.5 text-xs">
        <div class="flex flex-wrap gap-2">
          <UiBadge tone="info">{{ selectedLog.front }}:{{ selectedLog.port }}</UiBadge>
          <UiBadge :tone="selectedLog.status < 400 ? 'success' : 'danger'">
            状态码 {{ selectedLog.status }}
          </UiBadge>
          <UiBadge tone="neutral">总耗时 {{ selectedLog.duration }} ms</UiBadge>
          <UiBadge v-if="selectedLog.duration_latency !== null && selectedLog.duration_latency !== undefined" tone="neutral">
            模拟时延 {{ selectedLog.duration_latency }} ms
          </UiBadge>
          <UiBadge v-if="selectedLog.client_id" tone="neutral">
            客户端 {{ selectedLog.client_id }}
          </UiBadge>
          <UiBadge v-if="selectedLog.ip" tone="neutral">
            来源 {{ selectedLog.ip }}
          </UiBadge>
          <UiBadge v-if="selectedLog.error" tone="danger">{{ selectedLog.error }}</UiBadge>
        </div>

        <div class="rounded-lg border border-slate-200 bg-slate-50 p-2.5 font-mono text-[11px] text-slate-700">
          <div class="break-all">
            {{ selectedLog.method }} {{ selectedLog.path }}<span v-if="selectedLog.query">?{{ selectedLog.query }}</span>
          </div>
        </div>

        <UiCodeBlock
          :code="formatPayload(selectedLog.in)"
          label="入站请求报文（已脱敏）"
          language="json"
          max-height-class="max-h-56"
        />

        <UiCodeBlock
          :code="formatPayload(selectedLog.out)"
          label="出站响应报文（已脱敏）"
          language="json"
          max-height-class="max-h-56"
        />
      </div>
    </UiDialog>

    <UiDialog
      v-model:open="logPolicyOpen"
      title="日志压缩策略"
      test-id="logs-policy-dialog"
    >
      <form class="space-y-4" @submit.prevent="saveLogPolicy">
        <div class="grid gap-3 sm:grid-cols-2">
          <UiInput
            :model-value="logPolicyForm.log_rotate_hours"
            type="number"
            :min="1"
            :max="168"
            label="压缩间隔 (小时)"
            placeholder="1"
            test-id="logs-rotate-hours-input"
            @update:model-value="(v) => (logPolicyForm.log_rotate_hours = Number(v))"
          />
          <UiInput
            :model-value="logPolicyForm.log_retain_hours"
            type="number"
            :min="1"
            :max="8760"
            label="保留时长 (小时)"
            placeholder="3"
            test-id="logs-retain-hours-input"
            @update:model-value="(v) => (logPolicyForm.log_retain_hours = Number(v))"
          />
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <UiButton variant="secondary" @click="logPolicyOpen = false">取消</UiButton>
          <UiButton
            type="submit"
            :loading="logPolicySaving"
            test-id="logs-policy-save-btn"
          >
            保存
          </UiButton>
        </div>
      </form>
    </UiDialog>
  </div>
</template>
