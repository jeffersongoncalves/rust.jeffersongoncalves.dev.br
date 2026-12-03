<script setup lang="ts">
import { computed, ref } from 'vue';
import Layout from '../components/Layout.vue';
import { useI18n } from '../i18n';

const props = defineProps<{ copy: Record<string, string> | null; body: string | null; endpoint: string }>();

const { t } = useI18n();
const tab = ref('claude-code');

const snippets = computed<Record<string, { label: string; file?: string; code: string }>>(() => {
    const url = props.endpoint;
    return {
        'claude-code': { label: 'Claude Code', code: `claude mcp add --transport http portfolio ${url}` },
        'claude-desktop': { label: 'Claude Desktop', code: url },
        cursor: { label: 'Cursor', file: '.cursor/mcp.json', code: JSON.stringify({ mcpServers: { portfolio: { url } } }, null, 2) },
        vscode: { label: 'VS Code', file: '.vscode/mcp.json', code: JSON.stringify({ servers: { portfolio: { type: 'http', url } } }, null, 2) },
        codex: { label: 'Codex', file: '~/.codex/config.toml', code: `[mcp_servers.portfolio]\nurl = "${url}"` },
        'gemini-cli': { label: 'Gemini CLI', file: '~/.gemini/settings.json', code: JSON.stringify({ mcpServers: { portfolio: { httpUrl: url } } }, null, 2) },
    };
});
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">{{ copy?.title }}</h1>
        <p class="mt-4 max-w-2xl text-lg text-ink-300">{{ copy?.sub }}</p>
        <p class="mt-4 max-w-2xl rounded-lg border border-amber-500/30 bg-amber-500/5 px-4 py-3 text-sm text-ink-200">{{ t('mcpHosted') }}</p>

        <section class="mt-12">
            <h2 class="text-xl text-ink-100">{{ copy?.setup_title }}</h2>
            <p class="mt-2 font-mono text-xs text-ink-400">{{ copy?.setup_note }}</p>

            <div class="mt-4 flex flex-wrap gap-2">
                <button
                    v-for="(snippet, key) in snippets"
                    :key="key"
                    type="button"
                    :class="tab === key ? 'border-amber-500/60 text-amber-400' : 'border-ink-700 text-ink-300 hover:text-ink-100'"
                    class="rounded-full border px-3 py-1 text-sm"
                    @click="tab = key"
                >
                    {{ snippet.label }}
                </button>
            </div>

            <div class="readme mt-6">
                <ol v-if="tab === 'claude-desktop'" class="list-inside list-decimal">
                    <li>{{ copy?.desktop_step_1 }}</li>
                    <li>{{ copy?.desktop_step_2 }}</li>
                    <li>{{ copy?.desktop_step_3 }}</li>
                </ol>
                <p v-if="snippets[tab].file" class="font-mono text-xs text-ink-400">{{ snippets[tab].file }}</p>
                <pre><code>{{ snippets[tab].code }}</code></pre>
            </div>
        </section>

        <!-- Sanitized by the main site before export. -->
        <article v-if="body" class="readme mt-12 max-w-4xl" v-html="body" />
    </Layout>
</template>
