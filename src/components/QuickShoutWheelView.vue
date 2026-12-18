<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { emitTo, listen, type UnlistenFn } from '@tauri-apps/api/event'
import WheelFace from './WheelFace.vue'
import { defaults, type WheelOptions } from '@/wheel'

import type { QuickShout } from '@/types/ipc'

const OPEN_EVENT = 'quick-shout-wheel-show'
const CLOSE_EVENT = 'quick-shout-wheel-finish'
const MOUSE_DELTA_EVENT = 'quick-shout-wheel-mouse-delta'
const SELECTED_EVENT = 'quick-shout-wheel-selected'
const WHEEL_SIZE = 520
const options = ref<WheelOptions>(defaults)
const wheelScale = ref(1)
function fitWheel(): void {
  const side = Math.min(window.innerWidth, window.innerHeight)
  wheelScale.value = Math.max(0, side - 4) / WHEEL_SIZE
}

const CENTER = WHEEL_SIZE / 2
const MAX_CURSOR_RADIUS = 170
const MIN_SELECTION_RADIUS = 32
const unlisteners: UnlistenFn[] = []

const visible = ref(false)
const phrases = ref<QuickShout[]>([])

const selectedIndex = ref(-1)
const cursor = ref({ x: CENTER, y: CENTER })

const cursorStyle = computed(() => ({
  left: String(cursor.value.x) + 'px',
  top: String(cursor.value.y) + 'px',
}))

function trackMouse(dx: number, dy: number): void {
  const scale = options.value.sensitivity
  let x = cursor.value.x - CENTER + dx * scale
  let y = cursor.value.y - CENTER + dy * scale
  const distance = Math.hypot(x, y)
  if (distance > MAX_CURSOR_RADIUS) {
    const factor = MAX_CURSOR_RADIUS / distance
    x *= factor
    y *= factor
  }
  cursor.value = { x: CENTER + x, y: CENTER + y }
  if (Math.hypot(x, y) < MIN_SELECTION_RADIUS || phrases.value.length === 0) {
    selectedIndex.value = -1
    return
  }
  let angle = Math.atan2(y, x) + Math.PI / 2 - options.value.rotation * Math.PI / 180
  if (angle < 0) angle += Math.PI * 2
  const sector = Math.PI * 2 / phrases.value.length
  selectedIndex.value = Math.floor((angle + sector / 2) / sector) % phrases.value.length
}

async function finishWheel(): Promise<void> {
  if (!visible.value) return
  visible.value = false
  const selected = selectedIndex.value >= 0 ? phrases.value[selectedIndex.value] : undefined
  selectedIndex.value = -1

  if (selected) await emitTo('main', SELECTED_EVENT, selected)
}

function onBlur() {
  if (visible.value) void emitTo('main', 'quick-shout-wheel-cancel')
}

function cancel(event: KeyboardEvent) {
  if (visible.value && event.code === 'Escape' && !event.repeat) void emitTo('main', 'quick-shout-wheel-cancel')
}

onMounted(async () => {
  window.addEventListener('resize', fitWheel)
  window.addEventListener('keydown', cancel)
  window.addEventListener('blur', onBlur)
  document.documentElement.classList.add('quick-shout-wheel-document')
  unlisteners.push(
    await listen<{ phrases: QuickShout[]; options: WheelOptions }>(OPEN_EVENT, (event) => {
      window.getSelection()?.removeAllRanges()
      phrases.value = event.payload.phrases.slice(0, 12)
      options.value = event.payload.options
      fitWheel()
      cursor.value = { x: CENTER, y: CENTER }
      selectedIndex.value = -1
      visible.value = phrases.value.length > 0

    }),
    await listen<{ dx: number; dy: number }>(MOUSE_DELTA_EVENT, (event) => {
      if (visible.value) trackMouse(event.payload.dx, event.payload.dy)
    }),
    await listen<boolean>(CLOSE_EVENT, (event) => {
      if (!event.payload) selectedIndex.value = -1
      void finishWheel()
    }),
  )
})

onUnmounted(() => {
  window.removeEventListener('resize', fitWheel)
  window.removeEventListener('keydown', cancel)
  window.removeEventListener('blur', onBlur)
  document.documentElement.classList.remove('quick-shout-wheel-document')
  for (const unlisten of unlisteners.splice(0)) unlisten()
})
</script>

<template>
  <div v-if="visible" class="wheel-viewport"
    @selectstart.prevent @dragstart.prevent @mousedown.prevent @contextmenu.prevent>
    <WheelFace :phrases="phrases" :options="options" :selected="selectedIndex"
      :style="{ transform: 'scale(' + wheelScale + ')' }">
      <span class="dot" :style="cursorStyle" />
    </WheelFace>
  </div>
</template>
<style>
html.quick-shout-wheel-document, html.quick-shout-wheel-document body, html.quick-shout-wheel-document #app {
  background: transparent !important; margin:0; padding:0; min-width:0; min-height:0; overflow:hidden;
}
/* The game overlay uses Raw Input for aiming, never DOM text selection. */
html.quick-shout-wheel-document,
html.quick-shout-wheel-document * {
  -webkit-user-select: none;
  user-select: none;
  -webkit-user-drag: none;
}
.wheel-viewport {
  position: fixed;
  inset: 0;
  display: grid;
  place-content: center;
  cursor: none;
  overflow: hidden;
}
.quick-shout-wheel-document .dot { position:absolute; width:12px; height:12px; border-radius:50%; transform:translate(-50%,-50%); background:#fff; border:2px solid #11140f; }
</style>
