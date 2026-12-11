<script setup lang="ts">
import { computed, ref } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { NAlert, NButton, NInput } from "naive-ui";
import { api } from "../api";
import { searchBookCatalogue, type BookSearchField, type CatalogueBook } from "../utils/bookCatalogue";

const fields: { label: string; value: BookSearchField; placeholder: string }[] = [
  { label: "书名", value: "title", placeholder: "例如：小王子" },
  { label: "作者", value: "author", placeholder: "例如：Antoine de Saint-Exupéry" },
  { label: "ISBN", value: "isbn", placeholder: "例如：9787544270878" },
];
const field = ref<BookSearchField>("title");
const value = ref("");
const books = ref<CatalogueBook[] | null>(null);
const busy = ref(false);
const error = ref("");
const sourceError = ref("");
const placeholder = computed(() => fields.find(option => option.value === field.value)?.placeholder ?? "");
function changeField() {
  books.value = null;
  error.value = sourceError.value = "";
}

async function search() {
  if (busy.value || !value.value.trim()) return;
  busy.value = true;
  books.value = null;
  error.value = sourceError.value = "";
  try {
    books.value = await searchBookCatalogue(value.value, field.value);
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = false;
  }
}

async function openSource(event: MouseEvent, url: string) {
  if (!isTauri()) return;
  event.preventDefault();
  sourceError.value = "";
  try { await api.openAiSource(url); }
  catch { sourceError.value = "未能打开目录网页。可右键复制来源链接，再用浏览器打开。"; }
}
</script>

<template>
  <section class="books" aria-label="图书查询">
    <p>联网查询 Open Library 书目，不需要 AI 模型或 API Key。查询时会把你输入的关键词发给 Open Library，不发送工作台数据，也不提供图书全文。</p>
    <form @submit.prevent="search">
      <select v-model="field" aria-label="查找字段" :disabled="busy" @change="changeField">
        <option v-for="option in fields" :key="option.value" :value="option.value">{{ option.label }}</option>
      </select>
      <n-input v-model:value="value" :input-props="{ 'aria-label': '图书查询关键词' }" :placeholder="placeholder" :maxlength="160" :disabled="busy" clearable />
      <n-button attr-type="submit" type="primary" :loading="busy" :disabled="busy || !value.trim()">查图书</n-button>
    </form>
    <p v-if="busy" role="status">正在查询书目…</p>
    <n-alert v-if="error || sourceError" type="error" role="alert">{{ error || sourceError }}</n-alert>
    <p v-else-if="books?.length === 0" role="status">这次没有找到书目。目录对部分中文图书收录有限，可以试试 ISBN、原文书名或拼音。</p>
    <template v-else-if="books?.length">
      <p role="status">显示 {{ books.length }} 条目录结果。</p>
      <ol class="results" aria-label="图书结果">
        <li v-for="book in books" :key="book.url">
          <strong>{{ book.title }}</strong>
          <span v-if="book.authors.length">作者：{{ book.authors.join('、') }}</span>
          <span v-if="book.firstPublished">目录年份：{{ book.firstPublished }}</span>
          <a :href="book.url" target="_blank" rel="noopener noreferrer" @click="openSource($event, book.url)">Open Library 来源</a>
        </li>
      </ol>
    </template>
  </section>
</template>
<style scoped>
.books { padding: 8px 20px 18px; border-top: 1px solid #e7ede8; }
.books p { color: #53685e; }
form { display: grid; grid-template-columns: 7em minmax(8em,1fr) auto; gap: 8px; margin-bottom: 12px; }
select { font: inherit; color: inherit; background: #fff; border: 1px solid #c9d7ce; border-radius: 5px; padding: 0 7px; }
.results { display: grid; gap: 10px; padding: 0; list-style: none; }
.results li { display: grid; gap: 4px; padding: 10px 14px; border: 1px solid #d9e4dc; border-radius: 8px; overflow-wrap: anywhere; }
.results a { color: #285c48; justify-self: start; }
</style>
