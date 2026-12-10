<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";

import {
  clearImages,
  deleteImage,
  fetchImages,
  imageRawUrl,
  resetImages,
  uploadImages,
} from "../../api/assets";
import { ApiRequestError } from "../../api/http";
import type { ImageMeta, ImageScene } from "../../api/types";
import { useToast } from "../../composables/useToast";
import UiBadge from "../ui/UiBadge.vue";
import UiButton from "../ui/UiButton.vue";
import UiCard from "../ui/UiCard.vue";
import UiDialog from "../ui/UiDialog.vue";
import UiSelect from "../ui/UiSelect.vue";

const { push } = useToast();

const sceneOptions = [
  { value: "article_cover", label: "文章封面" },
  { value: "avatar", label: "用户头像" },
  { value: "banner", label: "横幅海报" },
] as const;

const filterOptions = [
  { value: "all", label: "全部场景" },
  ...sceneOptions,
] as const;

const selectedScene = ref<ImageScene>("article_cover");
const filterScene = ref("all");
const pendingFiles = ref<File[]>([]);
const fileInputRef = ref<HTMLInputElement | null>(null);

const loading = ref(false);
const uploading = ref(false);
const deleting = ref(false);
const resetting = ref(false);
const resetConfirmOpen = ref(false);
const clearConfirmOpen = ref(false);
const images = ref<ImageMeta[]>([]);
const selectedIds = ref<string[]>([]);

const PAGE_SIZE = 24;
const currentPage = ref(1);

const filteredImages = computed(() => {
  if (filterScene.value === "all") {
    return images.value;
  }
  return images.value.filter((img) => img.scene === filterScene.value);
});

const totalPages = computed(() => Math.max(1, Math.ceil(filteredImages.value.length / PAGE_SIZE)));

const pagedImages = computed(() => {
  const start = (currentPage.value - 1) * PAGE_SIZE;
  return filteredImages.value.slice(start, start + PAGE_SIZE);
});

watch(filterScene, () => {
  currentPage.value = 1;
});

watch(totalPages, (pages) => {
  if (currentPage.value > pages) {
    currentPage.value = pages;
  }
});

const sceneCounts = computed(() => {
  let cover = 0;
  let avatar = 0;
  let banner = 0;
  for (const img of images.value) {
    if (img.scene === "article_cover") cover += 1;
    else if (img.scene === "avatar") avatar += 1;
    else if (img.scene === "banner") banner += 1;
  }
  return { cover, avatar, banner };
});

function parseScene(raw: string): ImageScene {
  if (raw === "avatar" || raw === "banner") {
    return raw;
  }
  return "article_cover";
}

function sceneLabel(scene: ImageScene): string {
  if (scene === "avatar") {
    return "用户头像";
  }
  if (scene === "banner") {
    return "横幅海报";
  }
  return "文章封面";
}

async function loadImages(): Promise<void> {
  loading.value = true;
  try {
    const res = await fetchImages();
    images.value = res.items;
    selectedIds.value = selectedIds.value.filter((id) =>
      res.items.some((item) => item.id === id),
    );
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "图片列表读取失败", "error");
  } finally {
    loading.value = false;
  }
}

function onFilesChanged(event: Event): void {
  const input = event.target;
  if (input instanceof HTMLInputElement && input.files) {
    pendingFiles.value = Array.from(input.files);
  }
}

function onDropFiles(event: DragEvent): void {
  const files = event.dataTransfer?.files;
  if (files && files.length > 0) {
    pendingFiles.value = Array.from(files);
  }
}

async function handleUpload(): Promise<void> {
  if (pendingFiles.value.length === 0) {
    return;
  }
  uploading.value = true;
  try {
    await uploadImages(selectedScene.value, pendingFiles.value);
    pendingFiles.value = [];
    if (fileInputRef.value) {
      fileInputRef.value.value = "";
    }
    push("图片导入成功", "success");
    await loadImages();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "图片导入失败", "error");
  } finally {
    uploading.value = false;
  }
}

async function handleDeleteOne(id: string): Promise<void> {
  deleting.value = true;
  try {
    await deleteImage(id);
    push("图片已删除", "info");
    await loadImages();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "删除失败", "error");
  } finally {
    deleting.value = false;
  }
}

async function handleBatchDelete(): Promise<void> {
  if (selectedIds.value.length === 0) {
    return;
  }
  deleting.value = true;
  try {
    for (const id of [...selectedIds.value]) {
      await deleteImage(id);
    }
    selectedIds.value = [];
    push("已批量删除选中图片", "info");
    await loadImages();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "批量删除失败", "error");
    await loadImages();
  } finally {
    deleting.value = false;
  }
}

async function handleResetDefault(): Promise<void> {
  resetting.value = true;
  try {
    const res = await resetImages();
    resetConfirmOpen.value = false;
    selectedIds.value = [];
    push(`已恢复 ${res.restored} 张默认图片`, "success");
    await loadImages();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "恢复默认失败", "error");
  } finally {
    resetting.value = false;
  }
}

async function handleClearAll(): Promise<void> {
  deleting.value = true;
  try {
    const res = await clearImages();
    clearConfirmOpen.value = false;
    selectedIds.value = [];
    push(`已清空 ${res.deleted} 张图片`, "info");
    await loadImages();
  } catch (err) {
    push(err instanceof ApiRequestError ? err.message : "清空失败", "error");
  } finally {
    deleting.value = false;
  }
}

function toggleSelect(id: string): void {
  if (selectedIds.value.includes(id)) {
    selectedIds.value = selectedIds.value.filter((item) => item !== id);
  } else {
    selectedIds.value = [...selectedIds.value, id];
  }
}

function formatBytes(size: number): string {
  if (size < 1024) {
    return `${size} B`;
  }
  if (size < 1024 * 1024) {
    return `${(size / 1024).toFixed(1)} KB`;
  }
  return `${(size / (1024 * 1024)).toFixed(2)} MB`;
}

onMounted(() => {
  void loadImages();
});
</script>

<template>
  <div class="min-w-0 space-y-4">
    <UiCard title="图片导入">
      <div
        class="grid min-w-0 gap-4 md:grid-cols-[220px_minmax(0,1fr)_auto] md:items-end"
        @dragover.prevent
        @drop.prevent="onDropFiles"
      >
        <UiSelect
          :model-value="selectedScene"
          :options="sceneOptions"
          label="场景分类"
          test-id="image-scene-select"
          @update:model-value="(v) => (selectedScene = parseScene(v))"
        />

        <label class="block min-w-0">
          <span class="mb-1.5 block text-xs font-medium text-slate-700">
            选择图片文件（支持 PNG / JPEG / GIF / WebP）
          </span>
          <input
            ref="fileInputRef"
            type="file"
            multiple
            accept="image/png,image/jpeg,image/gif,image/webp"
            data-testid="image-file-input"
            class="block w-full cursor-pointer rounded-lg border border-dashed border-slate-300 bg-slate-50 px-3 py-1.5 text-xs text-slate-700 transition-colors file:mr-3 file:cursor-pointer file:rounded-md file:border-0 file:bg-slate-900 file:px-2.5 file:py-1 file:text-xs file:font-medium file:text-white hover:border-slate-400"
            @change="onFilesChanged"
          />
        </label>

        <div class="flex items-center justify-end gap-2">
          <span v-if="pendingFiles.length > 0" class="text-xs text-slate-500">
            待导入 {{ pendingFiles.length }} 张
          </span>
          <UiButton
            variant="primary"
            :disabled="pendingFiles.length === 0"
            :loading="uploading"
            test-id="image-upload-btn"
            @click="handleUpload"
          >
            导入图片
          </UiButton>
        </div>
      </div>
    </UiCard>

    <UiCard title="已导入素材">
      <template #actions>
        <div class="flex flex-wrap items-center gap-2">
          <UiBadge tone="neutral" data-testid="image-total-count">共 {{ images.length }} 张</UiBadge>
          <UiBadge tone="neutral">封面 {{ sceneCounts.cover }}</UiBadge>
          <UiBadge tone="neutral">头像 {{ sceneCounts.avatar }}</UiBadge>
          <UiBadge tone="neutral">横幅 {{ sceneCounts.banner }}</UiBadge>
          <div class="w-36">
            <UiSelect
              v-model="filterScene"
              :options="filterOptions"
              test-id="image-filter-select"
            />
          </div>
          <UiButton
            v-if="selectedIds.length > 0"
            size="sm"
            variant="danger"
            :loading="deleting"
            test-id="image-batch-delete"
            @click="handleBatchDelete"
          >
            批量删除 ({{ selectedIds.length }})
          </UiButton>
          <UiButton
            size="sm"
            variant="secondary"
            :loading="resetting"
            test-id="image-reset-btn"
            @click="resetConfirmOpen = true"
          >
            恢复默认
          </UiButton>
          <UiButton
            v-if="images.length > 0"
            size="sm"
            variant="danger"
            :loading="deleting"
            test-id="image-clear-btn"
            @click="clearConfirmOpen = true"
          >
            清空
          </UiButton>
          <UiButton size="sm" variant="secondary" :loading="loading" @click="loadImages">
            刷新
          </UiButton>
        </div>
      </template>

      <div
        v-if="filteredImages.length === 0"
        class="py-10 text-center text-sm text-slate-500"
      >
        暂无图片素材
      </div>

      <div v-else class="space-y-4">
        <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <div
            v-for="img in pagedImages"
            :key="img.id"
            :data-testid="`image-item-${img.id}`"
            class="flex h-full min-w-0 flex-col overflow-hidden rounded-xl border border-slate-200 bg-white shadow-2xs transition-colors hover:border-slate-300"
          >
            <div class="relative aspect-video bg-slate-100">
              <img
                :src="imageRawUrl(img.id)"
                :alt="img.filename"
                loading="lazy"
                class="h-full w-full object-contain"
              />
              <input
                type="checkbox"
                :checked="selectedIds.includes(img.id)"
                class="absolute top-2 left-2 h-4 w-4 cursor-pointer rounded border-slate-300"
                :aria-label="img.filename"
                @change="toggleSelect(img.id)"
              />
            </div>
            <div class="flex flex-1 flex-col p-3 text-xs">
              <div class="flex items-center justify-between gap-2">
                <span class="truncate font-medium text-slate-900" :title="img.filename">
                  {{ img.filename }}
                </span>
                <UiBadge tone="info">{{ sceneLabel(img.scene) }}</UiBadge>
              </div>
              <div class="mt-1.5 flex items-center justify-between text-slate-500">
                <span>{{ img.width }}×{{ img.height }}</span>
                <span>{{ formatBytes(img.size) }}</span>
              </div>
              <p class="mt-1 truncate font-mono text-[11px] text-slate-500" :title="img.ahash">
                aHash {{ img.ahash }}
              </p>
              <div class="mt-auto flex justify-end border-t border-slate-100 pt-2.5">
                <UiButton
                  size="sm"
                  variant="danger"
                  :disabled="deleting"
                  :test-id="`image-delete-${img.id}`"
                  @click="handleDeleteOne(img.id)"
                >
                  删除
                </UiButton>
              </div>
            </div>
          </div>
        </div>

        <div
          v-if="totalPages > 1"
          class="flex items-center justify-between border-t border-slate-100 pt-3 text-xs text-slate-600"
        >
          <span>
            第 {{ currentPage }} / {{ totalPages }} 页（当前筛选 {{ filteredImages.length }} 张）
          </span>
          <div class="flex items-center gap-2">
            <UiButton
              size="sm"
              variant="secondary"
              :disabled="currentPage <= 1"
              test-id="image-page-prev"
              @click="currentPage -= 1"
            >
              上一页
            </UiButton>
            <UiButton
              size="sm"
              variant="secondary"
              :disabled="currentPage >= totalPages"
              test-id="image-page-next"
              @click="currentPage += 1"
            >
              下一页
            </UiButton>
          </div>
        </div>
      </div>
    </UiCard>

    <UiDialog v-model:open="resetConfirmOpen" title="恢复默认图片">
      <p class="text-sm text-slate-600">
        当前图片库将被替换为 500 张内置 3 场景默认基准图（文章封面 200 张、用户头像 150 张、横幅海报 150 张，单张 20–80 KB JPEG）。
      </p>
      <div class="mt-4 flex justify-end gap-2">
        <UiButton variant="secondary" @click="resetConfirmOpen = false">取消</UiButton>
        <UiButton
          variant="primary"
          :loading="resetting"
          test-id="image-reset-confirm"
          @click="handleResetDefault"
        >
          恢复
        </UiButton>
      </div>
    </UiDialog>

    <UiDialog v-model:open="clearConfirmOpen" title="清空图片素材">
      <p class="text-sm text-slate-600">
        将删除当前全部 {{ images.length }} 张图片。若图片相关业务子接口处于运行中，需先停用后再清空。
      </p>
      <div class="mt-4 flex justify-end gap-2">
        <UiButton variant="secondary" @click="clearConfirmOpen = false">取消</UiButton>
        <UiButton
          variant="danger"
          :loading="deleting"
          test-id="image-clear-confirm"
          @click="handleClearAll"
        >
          清空
        </UiButton>
      </div>
    </UiDialog>
  </div>
</template>
