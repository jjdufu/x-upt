<script setup lang="ts">
import { onMounted, reactive, ref } from "vue";

import {
  clearPosts,
  createPost,
  deletePost,
  fetchPosts,
  importPosts,
  resetPosts,
  updatePost,
} from "../../api/assets";
import { ApiRequestError, isNumber, isRecord, isString } from "../../api/http";
import type { PostInput, PostRecord } from "../../api/types";
import { useToast } from "../../composables/useToast";
import UiBadge from "../ui/UiBadge.vue";
import UiButton from "../ui/UiButton.vue";
import UiCard from "../ui/UiCard.vue";
import UiDialog from "../ui/UiDialog.vue";
import UiInput from "../ui/UiInput.vue";

const { push } = useToast();

const loading = ref(false);
const saving = ref(false);
const importing = ref(false);
const resetting = ref(false);
const clearing = ref(false);
const resetConfirmOpen = ref(false);
const clearConfirmOpen = ref(false);
const keyword = ref("");
const page = ref(1);
const pageSize = 50;
const total = ref(0);
const items = ref<PostRecord[]>([]);

const editOpen = ref(false);
const editingId = ref<number | null>(null);
const postForm = reactive({
  id: "",
  userId: 1,
  title: "",
  body: "",
});

const importOpen = ref(false);
const importJsonText = ref("");

function isPostInputItem(value: unknown): value is PostInput {
  return (
    isRecord(value) &&
    (value.id === undefined || isNumber(value.id)) &&
    isNumber(value.userId) &&
    isString(value.title) &&
    isString(value.body)
  );
}

async function loadPosts(): Promise<void> {
  loading.value = true;
  try {
    const res = await fetchPosts(page.value, pageSize, keyword.value);
    items.value = res.items;
    total.value = res.total;
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "帖子读取失败", "error");
  } finally {
    loading.value = false;
  }
}

function openCreate(): void {
  editingId.value = null;
  postForm.id = "";
  postForm.userId = 1;
  postForm.title = "";
  postForm.body = "";
  editOpen.value = true;
}

function openEdit(post: PostRecord): void {
  editingId.value = post.id;
  postForm.id = String(post.id);
  postForm.userId = post.userId;
  postForm.title = post.title;
  postForm.body = post.body;
  editOpen.value = true;
}

async function handleSavePost(): Promise<void> {
  saving.value = true;
  try {
    const payload: PostInput = {
      userId: Number(postForm.userId),
      title: postForm.title.trim(),
      body: postForm.body.trim(),
    };
    if (editingId.value === null) {
      if (postForm.id.trim().length > 0) {
        payload.id = Number(postForm.id);
      }
      await createPost(payload);
    } else {
      await updatePost(editingId.value, payload);
    }
    editOpen.value = false;
    push("帖子已保存", "success");
    await loadPosts();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "保存失败", "error");
  } finally {
    saving.value = false;
  }
}

async function handleDeletePost(id: number): Promise<void> {
  try {
    await deletePost(id);
    push("帖子已删除", "info");
    await loadPosts();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "删除失败", "error");
  }
}

async function onJsonFileSelected(event: Event): Promise<void> {
  const input = event.target;
  if (input instanceof HTMLInputElement && input.files && input.files[0]) {
    importJsonText.value = await input.files[0].text();
  }
}

function formatImportJson(): void {
  try {
    const parsed: unknown = JSON.parse(importJsonText.value);
    importJsonText.value = JSON.stringify(parsed, null, 2);
  } catch {
    push("请输入合法的 JSON 数组", "error");
  }
}

async function handleBatchImport(): Promise<void> {
  importing.value = true;
  try {
    const parsed: unknown = JSON.parse(importJsonText.value);
    const arr = Array.isArray(parsed)
      ? parsed
      : isRecord(parsed) && Array.isArray(parsed.items)
        ? parsed.items
        : null;
    if (!arr || !arr.every(isPostInputItem)) {
      push("JSON 结构须为包含 userId、title、body 的数组", "error");
      return;
    }
    await importPosts(arr);
    importOpen.value = false;
    importJsonText.value = "";
    push("批量导入成功", "success");
    await loadPosts();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "导入失败", "error");
  } finally {
    importing.value = false;
  }
}

function handleSearch(): void {
  page.value = 1;
  void loadPosts();
}

async function handleResetDefault(): Promise<void> {
  resetting.value = true;
  try {
    const res = await resetPosts();
    resetConfirmOpen.value = false;
    page.value = 1;
    keyword.value = "";
    push(`已恢复 ${res.restored} 条默认帖子`, "success");
    await loadPosts();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "恢复默认失败", "error");
  } finally {
    resetting.value = false;
  }
}

async function handleClearAll(): Promise<void> {
  clearing.value = true;
  try {
    const res = await clearPosts();
    clearConfirmOpen.value = false;
    page.value = 1;
    push(`已清空 ${res.deleted} 条帖子`, "info");
    await loadPosts();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "清空失败", "error");
  } finally {
    clearing.value = false;
  }
}

onMounted(() => {
  void loadPosts();
});
</script>

<template>
  <div class="min-w-0 space-y-4">
    <UiCard title="帖子数据">
      <template #actions>
        <div class="flex flex-wrap items-center gap-2">
          <UiBadge tone="neutral">总数 {{ total }}</UiBadge>
          <div class="w-48">
            <UiInput
              v-model="keyword"
              type="search"
              placeholder="输入标题或正文关键词"
              test-id="post-keyword-input"
              @keyup.enter="handleSearch"
            />
          </div>
          <UiButton size="sm" variant="secondary" test-id="post-refresh-btn" :loading="loading" @click="handleSearch">
            搜索
          </UiButton>
          <UiButton
            size="sm"
            variant="secondary"
            :loading="resetting"
            test-id="post-reset-btn"
            @click="resetConfirmOpen = true"
          >
            恢复默认
          </UiButton>
          <UiButton
            v-if="total > 0"
            size="sm"
            variant="danger"
            :loading="clearing"
            test-id="post-clear-btn"
            @click="clearConfirmOpen = true"
          >
            清空
          </UiButton>
          <UiButton size="sm" variant="secondary" test-id="post-import-open" @click="importOpen = true">
            批量导入
          </UiButton>
          <UiButton size="sm" variant="primary" test-id="post-create-open" @click="openCreate">
            新建帖子
          </UiButton>
        </div>
      </template>

      <div v-if="items.length === 0" class="py-10 text-center text-sm text-slate-500">
        暂无帖子记录
      </div>

      <div v-else class="min-w-0">
        <div class="space-y-2.5 md:hidden">
          <div
            v-for="p in items"
            :key="`m-${p.id}`"
            class="flex flex-col rounded-lg border border-slate-200 bg-white p-3 text-xs"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="font-semibold text-slate-900">#{{ p.id }} · {{ p.title }}</span>
              <UiBadge tone="neutral">作者 {{ p.userId }}</UiBadge>
            </div>
            <p class="mt-1 break-words text-slate-600">{{ p.body }}</p>
            <div class="mt-auto flex justify-end gap-2 pt-2.5">
              <UiButton size="sm" variant="secondary" @click="openEdit(p)">
                编辑
              </UiButton>
              <UiButton size="sm" variant="danger" @click="handleDeletePost(p.id)">
                删除
              </UiButton>
            </div>
          </div>
        </div>

        <div class="hidden min-w-0 md:block">
          <table class="w-full table-fixed divide-y divide-slate-200 text-left text-xs">
            <thead class="bg-slate-50 text-slate-600">
              <tr>
                <th class="w-20 px-3 py-2 font-medium">编号</th>
                <th class="w-24 px-3 py-2 font-medium">作者编号</th>
                <th class="w-64 px-3 py-2 font-medium">标题</th>
                <th class="px-3 py-2 font-medium">正文摘要</th>
                <th class="w-36 px-3 py-2 text-right font-medium">操作</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-for="p in items" :key="p.id" :data-testid="`post-row-${p.id}`">
                <td class="px-3 py-2 font-mono text-slate-700">{{ p.id }}</td>
                <td class="px-3 py-2 font-mono text-slate-700">{{ p.userId }}</td>
                <td class="truncate px-3 py-2 font-medium text-slate-900" :title="p.title">
                  {{ p.title }}
                </td>
                <td class="truncate px-3 py-2 text-slate-500" :title="p.body">
                  {{ p.body }}
                </td>
                <td class="px-3 py-2 text-right">
                  <div class="inline-flex items-center justify-end gap-1.5">
                    <UiButton
                      size="sm"
                      variant="secondary"
                      :test-id="`post-edit-${p.id}`"
                      @click="openEdit(p)"
                    >
                      编辑
                    </UiButton>
                    <UiButton
                      size="sm"
                      variant="danger"
                      :test-id="`post-delete-${p.id}`"
                      @click="handleDeletePost(p.id)"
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

      <div
        v-if="total > pageSize"
        class="mt-4 flex items-center justify-between border-t border-slate-100 pt-3 text-xs text-slate-600"
      >
        <span>第 {{ page }} 页</span>
        <div class="flex gap-2">
          <UiButton
            size="sm"
            variant="secondary"
            :disabled="page <= 1"
            @click="
              page -= 1;
              loadPosts();
            "
          >
            上一页
          </UiButton>
          <UiButton
            size="sm"
            variant="secondary"
            :disabled="page * pageSize >= total"
            @click="
              page += 1;
              loadPosts();
            "
          >
            下一页
          </UiButton>
        </div>
      </div>
    </UiCard>

    <UiDialog
      v-model:open="editOpen"
      :title="editingId === null ? '新建帖子' : `编辑帖子 #${editingId}`"
    >
      <form class="space-y-3" @submit.prevent="handleSavePost">
        <div class="grid gap-3 sm:grid-cols-2">
          <UiInput
            v-if="editingId === null"
            v-model="postForm.id"
            type="number"
            :min="1"
            label="帖子编号 (选填)"
            placeholder="留空自动分配"
          />
          <UiInput
            :model-value="postForm.userId"
            type="number"
            :min="1"
            label="作者用户编号"
            placeholder="1"
            test-id="post-userid-input"
            @update:model-value="(v) => (postForm.userId = Number(v))"
          />
        </div>
        <UiInput
          v-model="postForm.title"
          label="帖子标题"
          placeholder="请输入帖子标题"
          test-id="post-title-input"
        />
        <label class="block">
          <span class="mb-1.5 block text-xs font-medium text-slate-700">帖子正文</span>
          <textarea
            v-model="postForm.body"
            rows="4"
            placeholder="请输入帖子正文内容"
            data-testid="post-body-input"
            class="ui-textarea text-sm"
          />
        </label>
        <div class="flex justify-end gap-2 pt-2">
          <UiButton variant="secondary" @click="editOpen = false">取消</UiButton>
          <UiButton
            type="submit"
            variant="primary"
            :loading="saving"
            test-id="post-save-btn"
          >
            保存
          </UiButton>
        </div>
      </form>
    </UiDialog>

    <UiDialog v-model:open="importOpen" title="批量导入帖子 JSON" max-width="xl">
      <form class="space-y-3" @submit.prevent="handleBatchImport">
        <div class="flex flex-wrap items-end justify-between gap-2">
          <label class="block min-w-0 flex-1">
            <span class="mb-1.5 block text-xs font-medium text-slate-700">选择 JSON 文件</span>
            <input
              type="file"
              accept=".json,application/json"
              class="block w-full cursor-pointer text-xs text-slate-600 file:mr-3 file:cursor-pointer file:rounded-md file:border-0 file:bg-slate-900 file:px-2.5 file:py-1 file:text-xs file:text-white"
              @change="onJsonFileSelected"
            />
          </label>
          <UiButton size="sm" variant="secondary" @click="formatImportJson">
            格式化 JSON
          </UiButton>
        </div>
        <label class="block">
          <span class="mb-1.5 block text-xs font-medium text-slate-700">帖子 JSON 数组</span>
          <textarea
            v-model="importJsonText"
            rows="8"
            :placeholder="'[\n  {\n    &quot;id&quot;: 1,\n    &quot;userId&quot;: 1,\n    &quot;title&quot;: &quot;示例标题&quot;,\n    &quot;body&quot;: &quot;示例正文&quot;\n  }\n]'"
            data-testid="post-import-textarea"
            class="ui-textarea font-mono text-xs"
          />
        </label>
        <div class="flex justify-end gap-2 pt-2">
          <UiButton variant="secondary" @click="importOpen = false">取消</UiButton>
          <UiButton
            type="submit"
            variant="primary"
            :loading="importing"
            test-id="post-import-submit"
          >
            导入
          </UiButton>
        </div>
      </form>
    </UiDialog>

    <UiDialog v-model:open="resetConfirmOpen" title="恢复默认帖子">
      <p class="text-sm text-slate-600">
        当前帖子数据将被替换为 1,020 条内置默认帖子（编号 1 至 1020）。
      </p>
      <div class="mt-4 flex justify-end gap-2">
        <UiButton variant="secondary" @click="resetConfirmOpen = false">取消</UiButton>
        <UiButton
          variant="primary"
          :loading="resetting"
          test-id="post-reset-confirm"
          @click="handleResetDefault"
        >
          恢复
        </UiButton>
      </div>
    </UiDialog>

    <UiDialog v-model:open="clearConfirmOpen" title="清空帖子数据">
      <p class="text-sm text-slate-600">
        将删除当前全部 {{ total }} 条帖子。若帖子检索子接口处于运行中，需先停用后再清空。
      </p>
      <div class="mt-4 flex justify-end gap-2">
        <UiButton variant="secondary" @click="clearConfirmOpen = false">取消</UiButton>
        <UiButton
          variant="danger"
          :loading="clearing"
          test-id="post-clear-confirm"
          @click="handleClearAll"
        >
          清空
        </UiButton>
      </div>
    </UiDialog>
  </div>
</template>
