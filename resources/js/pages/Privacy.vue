<script setup lang="ts">
import Layout from '../components/Layout.vue';

defineProps<{ copy: Record<string, string> | null; updated: string; sections: { h: string; p: string[] }[] }>();
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">{{ copy?.title }}</h1>
        <p class="mt-4 max-w-2xl text-lg text-ink-300">{{ copy?.sub }}</p>
        <p class="mt-4 font-mono text-xs text-ink-400">{{ updated }}</p>

        <article class="readme mt-12 max-w-[72ch]">
            <template v-for="section in sections" :key="section.h">
                <h2>{{ section.h }}</h2>
                <p v-for="paragraph in section.p" :key="paragraph">{{ paragraph }}</p>
            </template>
        </article>
    </Layout>
</template>
