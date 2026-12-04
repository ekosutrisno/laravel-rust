<script setup lang="ts">
import { onMounted, onUnmounted, ref, useTemplateRef } from 'vue';

import sky from '../../images/sky.webp';

const canvas = useTemplateRef<HTMLCanvasElement>('canvas');
const rendering = ref(false);

let stop: (() => void) | undefined;
let cancelled = false;

onMounted(() => {
    import('../welcome/terrain')
        .then(({ renderTerrain }) => {
            if (cancelled || !canvas.value) return;
            return renderTerrain(canvas.value);
        })
        .then((dispose) => {
            if (!dispose) return;
            if (cancelled) return dispose();
            stop = dispose;
            rendering.value = true;
        })
        .catch(() => undefined);
});

onUnmounted(() => {
    cancelled = true;
    stop?.();
});
</script>

<!-- Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. -->
<template>
    <div
        v-if="!rendering"
        class="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
        :style="{ backgroundImage: `url(${sky})` }"
    />
    <canvas ref="canvas" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full" />
</template>
