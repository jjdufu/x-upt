<script setup lang="ts">
import { onMounted, reactive, ref } from "vue";

import { createApp, deleteApp, fetchApps, updateApp } from "../../api/assets";
import { ApiRequestError } from "../../api/http";
import type { AppMeta, AppUpsertPayload, BusinessMethodId } from "../../api/types";
import { useToast } from "../../composables/useToast";
import UiBadge from "../ui/UiBadge.vue";
import UiButton from "../ui/UiButton.vue";
import UiCard from "../ui/UiCard.vue";
import UiDialog from "../ui/UiDialog.vue";
import UiInput from "../ui/UiInput.vue";

const { push } = useToast();

const ALL_METHODS: ReadonlyArray<BusinessMethodId> = [
  "x_upt.posts.search",
  "x_upt.photos.render",
  "x_upt.imgdef.compare",
];

const loading = ref(false);
const saving = ref(false);
const apps = ref<AppMeta[]>([]);

const dialogOpen = ref(false);
const isEditing = ref(false);
const form = reactive({
  client_id: "",
  name: "",
  client_secret: "",
  methods: [...ALL_METHODS] as string[],
  rsa_public_pem: "",
});

async function loadApps(): Promise<void> {
  loading.value = true;
  try {
    const res = await fetchApps();
    apps.value = res.items;
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "凭据读取失败", "error");
  } finally {
    loading.value = false;
  }
}

function openCreate(): void {
  isEditing.value = false;
  form.client_id = "";
  form.name = "";
  form.client_secret = "";
  form.methods = [...ALL_METHODS];
  form.rsa_public_pem = "";
  dialogOpen.value = true;
}

function openEdit(app: AppMeta): void {
  isEditing.value = true;
  form.client_id = app.client_id;
  form.name = app.name;
  form.client_secret = "";
  form.methods = [...app.methods];
  form.rsa_public_pem = "";
  dialogOpen.value = true;
}

function toggleMethod(method: string): void {
  if (form.methods.includes(method)) {
    form.methods = form.methods.filter((m) => m !== method);
  } else {
    form.methods = [...form.methods, method];
  }
}

async function handleSave(): Promise<void> {
  saving.value = true;
  try {
    const payload: AppUpsertPayload = {
      client_id: form.client_id.trim(),
      client_secret: form.client_secret,
      name: form.name.trim() || form.client_id.trim(),
      methods: [...form.methods],
      rsa_public_pem:
        form.rsa_public_pem.trim().length > 0 ? form.rsa_public_pem.trim() : null,
    };
    if (isEditing.value) {
      await updateApp(payload.client_id, payload);
    } else {
      await createApp(payload);
    }
    dialogOpen.value = false;
    push("应用凭据已保存", "success");
    await loadApps();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "保存失败", "error");
  } finally {
    saving.value = false;
  }
}

async function handleDelete(clientId: string): Promise<void> {
  try {
    await deleteApp(clientId);
    push("应用凭据已删除", "info");
    await loadApps();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "删除失败", "error");
  }
}

onMounted(() => {
  void loadApps();
});
</script>

<template>
  <div class="min-w-0 space-y-4">
    <UiCard title="应用凭据">
      <template #actions>
        <UiButton size="sm" variant="secondary" :loading="loading" test-id="app-refresh-btn" @click="loadApps">
          刷新
        </UiButton>
        <UiButton size="sm" variant="primary" test-id="app-create-open" @click="openCreate">
          新建凭据
        </UiButton>
      </template>

      <div v-if="apps.length === 0" class="py-10 text-center text-sm text-slate-500">
        暂无应用凭据
      </div>

      <div v-else class="min-w-0">
        <div class="space-y-2.5 md:hidden">
          <div
            v-for="app in apps"
            :key="`m-${app.client_id}`"
            class="flex flex-col rounded-lg border border-slate-200 bg-white p-3 text-xs"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="font-mono font-semibold text-slate-900">{{ app.client_id }}</span>
              <span class="text-slate-600">{{ app.name }}</span>
            </div>
            <p class="mt-1 font-mono text-slate-500">密钥摘要：{{ app.secret_preview }}</p>
            <div class="mt-1.5 flex flex-wrap gap-1">
              <UiBadge v-for="m in app.methods" :key="m" tone="info">
                {{ m }}
              </UiBadge>
            </div>
            <div class="mt-auto flex justify-end gap-2 pt-2.5">
              <UiButton size="sm" variant="secondary" @click="openEdit(app)">
                编辑
              </UiButton>
              <UiButton size="sm" variant="danger" @click="handleDelete(app.client_id)">
                删除
              </UiButton>
            </div>
          </div>
        </div>

        <div class="hidden min-w-0 md:block">
          <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
            <thead class="bg-slate-50 text-slate-600">
              <tr>
                <th class="w-40 px-3 py-2 font-medium">客户端标识</th>
                <th class="w-40 px-3 py-2 font-medium">应用名称</th>
                <th class="w-32 px-3 py-2 font-medium">密钥摘要</th>
                <th class="w-28 px-3 py-2 font-medium">RSA 公钥</th>
                <th class="px-3 py-2 font-medium">授权子接口</th>
                <th class="w-36 px-3 py-2 text-right font-medium">操作</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-for="app in apps" :key="app.client_id" :data-testid="`app-row-${app.client_id}`">
                <td class="truncate px-3 py-2 font-mono font-medium text-slate-900">
                  {{ app.client_id }}
                </td>
                <td class="truncate px-3 py-2 text-slate-700">{{ app.name }}</td>
                <td class="truncate px-3 py-2 font-mono text-slate-500">
                  {{ app.secret_preview }}
                </td>
                <td class="px-3 py-2">
                  <UiBadge :tone="app.has_rsa_public_pem ? 'success' : 'neutral'">
                    {{ app.has_rsa_public_pem ? "已配置" : "未配置" }}
                  </UiBadge>
                </td>
                <td class="px-3 py-2">
                  <div class="flex flex-wrap gap-1">
                    <UiBadge v-for="m in app.methods" :key="m" tone="info">
                      {{ m }}
                    </UiBadge>
                  </div>
                </td>
                <td class="px-3 py-2 text-right">
                  <div class="inline-flex items-center justify-end gap-1.5">
                    <UiButton
                      size="sm"
                      variant="secondary"
                      :test-id="`app-edit-${app.client_id}`"
                      @click="openEdit(app)"
                    >
                      编辑
                    </UiButton>
                    <UiButton
                      size="sm"
                      variant="danger"
                      :test-id="`app-delete-${app.client_id}`"
                      @click="handleDelete(app.client_id)"
                    >
                      删除
                    </UiButton>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </UiCard>

    <UiDialog
      v-model:open="dialogOpen"
      :title="isEditing ? `编辑应用凭据 ${form.client_id}` : '新建应用凭据'"
    >
      <form class="space-y-3" @submit.prevent="handleSave">
        <div class="grid gap-3 sm:grid-cols-2">
          <UiInput
            v-model="form.client_id"
            :disabled="isEditing"
            label="客户端标识 (appId / client_id)"
            placeholder="输入客户端标识"
            test-id="app-client-id"
          />
          <UiInput
            v-model="form.name"
            label="应用名称"
            placeholder="输入应用显示名称"
            test-id="app-name"
          />
        </div>
        <UiInput
          v-model="form.client_secret"
          type="password"
          :label="isEditing ? '更新客户端密钥（留空保持原密钥不变）' : '客户端密钥 (8 至 128 位字符)'"
          placeholder="输入 8 至 128 位密钥"
          test-id="app-client-secret"
        />
        <div class="space-y-1.5">
          <span class="block text-xs font-medium text-slate-700">核心业务子接口授权（信封产品网关亦共用此凭据换票）</span>
          <div class="flex flex-wrap gap-2">
            <label
              v-for="m in ALL_METHODS"
              :key="m"
              class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium transition-all duration-150 select-none active:scale-[0.97]"
              :class="
                form.methods.includes(m)
                  ? 'border-slate-900 bg-slate-900 text-white shadow-2xs'
                  : 'border-slate-300 bg-white text-slate-700 hover:border-slate-400 hover:bg-slate-50'
              "
            >
              <input
                type="checkbox"
                class="sr-only"
                :checked="form.methods.includes(m)"
                @change="toggleMethod(m)"
              />
              <span class="font-mono">{{ m }}</span>
            </label>
          </div>
        </div>
        <label class="block">
          <span class="mb-1.5 block text-xs font-medium text-slate-700">
            RSA 公钥 PEM（选填，用于 JWT 非对称验签）
          </span>
          <textarea
            v-model="form.rsa_public_pem"
            rows="4"
            placeholder="选填：粘贴 RSA 公钥 PEM 内容"
            data-testid="app-rsa-pem"
            class="ui-textarea font-mono text-xs"
          />
        </label>
        <div class="flex justify-end gap-2 pt-2">
          <UiButton variant="secondary" @click="dialogOpen = false">取消</UiButton>
          <UiButton
            type="submit"
            variant="primary"
            :loading="saving"
            test-id="app-save-btn"
          >
            保存凭据
          </UiButton>
        </div>
      </form>
    </UiDialog>
  </div>
</template>
