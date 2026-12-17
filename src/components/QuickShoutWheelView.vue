<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { emitTo, listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'

import type { QuickShout } from '@/types/ipc'

const OPEN_EVENT = 'quick-shout-wheel-show'
const CLOSE_EVENT = 'quick-shout-wheel-finish'
const MOUSE_DELTA_EVENT = 'quick-shout-wheel-mouse-delta'
const SELECTED_EVENT = 'quick-shout-wheel-selected'
const WHEEL_SIZE = 520
const DEFAULT_SENSITIVITY = 0.24
const CENTER = WHEEL_SIZE / 2
const MAX_CURSOR_RADIUS = 170
const MIN_SELECTION_RADIUS = 32
const unlisteners: UnlistenFn[] = []
let pendingMouseDelta = { dx: 0, dy: 0 }

const visible = ref(false)
const phrases = ref<QuickShout[]>([])
const sensitivity = ref(DEFAULT_SENSITIVITY)
const selectedIndex = ref(-1)
const cursor = ref({ x: CENTER, y: CENTER })

const cursorStyle = computed(() => ({
  left: String(cursor.value.x) + 'px',
  top: String(cursor.value.y) + 'px',
}))

function phrasePosition(index: number): Record<string, string> {
  const angle = -Math.PI / 2 + (Math.PI * 2 * index) / Math.max(1, phrases.value.length)
  const radius = 130
  return {
    '--wheel-x': String(Math.cos(angle) * radius) + 'px',
    '--wheel-y': String(Math.sin(angle) * radius) + 'px',
  }
}

function trackMouse(dx: number, dy: number): void {
  const scale = sensitivity.value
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
  let angle = Math.atan2(y, x) + Math.PI / 2
  if (angle < 0) angle += Math.PI * 2
  const sector = Math.PI * 2 / phrases.value.length
  selectedIndex.value = Math.floor((angle + sector / 2) / sector) % phrases.value.length
}

async function finishWheel(): Promise<void> {
  if (!visible.value) {
    pendingMouseDelta = { dx: 0, dy: 0 }
    return
  }
  visible.value = false
  const selected = selectedIndex.value >= 0 ? phrases.value[selectedIndex.value] : undefined
  selectedIndex.value = -1
  await getCurrentWindow().hide()
  if (selected) await emitTo('main', SELECTED_EVENT, selected)
}

onMounted(async () => {
  document.documentElement.classList.add('quick-shout-wheel-document')
  unlisteners.push(
    await listen<{ phrases: QuickShout[]; sensitivity: number }>(OPEN_EVENT, (event) => {
      phrases.value = event.payload.phrases.slice(0, 12)
      sensitivity.value = Math.min(0.8, Math.max(0.08, event.payload.sensitivity || DEFAULT_SENSITIVITY))
      cursor.value = { x: CENTER, y: CENTER }
      selectedIndex.value = -1
      visible.value = phrases.value.length > 0
      if (visible.value) {
        trackMouse(pendingMouseDelta.dx, pendingMouseDelta.dy)
        pendingMouseDelta = { dx: 0, dy: 0 }
      }
    }),
    await listen<{ dx: number; dy: number }>(MOUSE_DELTA_EVENT, (event) => {
      if (visible.value) trackMouse(event.payload.dx, event.payload.dy)
      else {
        pendingMouseDelta.dx += event.payload.dx
        pendingMouseDelta.dy += event.payload.dy
      }
    }),
    await listen(CLOSE_EVENT, () => {
      void finishWheel()
    }),
  )
})

onUnmounted(() => {
  document.documentElement.classList.remove('quick-shout-wheel-document')
  for (const unlisten of unlisteners.splice(0)) unlisten()
})
</script>

<template>
  <main v-if="visible" class="quick-shout-wheel" aria-label="快捷发言轮盘">
    <section class="quick-shout-wheel__panel">
      <div class="quick-shout-wheel__ring">
        <button
          v-for="(phrase, index) in phrases"
          :key="phrase.label + '-' + index"
          class="quick-shout-wheel__item"
          :class="{ 'is-selected': selectedIndex === index }"
          type="button"
          :style="phrasePosition(index)"
          tabindex="-1"
        >
          <span class="quick-shout-wheel__index">{{ String(index + 1).padStart(2, '0') }}</span>
          <span class="quick-shout-wheel__label">{{ phrase.label || phrase.message }}</span>
        </button>
        <div class="quick-shout-wheel__center">
          <span class="quick-shout-wheel__eyebrow">QUICK COMMS</span>
          <strong>快捷发言</strong>
          <small>松开右 Shift 发送</small>
        </div>
        <span class="quick-shout-wheel__cursor" :style="cursorStyle" aria-hidden="true"></span>
      </div>
    </section>
  </main>
</template>

<style scoped>
:global(html.quick-shout-wheel-document),
:global(html.quick-shout-wheel-document body),
:global(html.quick-shout-wheel-document #app) {
  width: 100%;
  height: 100%;
  margin: 0;
  overflow: hidden;
  background: transparent !important;
}

.quick-shout-wheel {
  position: fixed;
  inset: 0;
  display: grid;
  place-items: center;
  color: var(--text-primary, #eef1ef);
  pointer-events: none;
  font-family: var(--font-sans, "Segoe UI", sans-serif);
}

.quick-shout-wheel__panel {
  width: 480px;
  height: 480px;
  border: 1px solid var(--line, rgba(195, 209, 211, .24));
  border-radius: 50%;
  background: radial-gradient(circle, rgba(13, 21, 26, .97) 0 23%, rgba(13, 21, 26, .88) 24% 67%, rgba(13, 21, 26, .58) 68% 100%);
  box-shadow: 0 18px 64px rgba(0, 0, 0, .4), inset 0 0 0 8px rgba(231, 185, 92, .035);
  position: relative;
}

.quick-shout-wheel__ring {
  position: absolute;
  inset: 0;
}

.quick-shout-wheel__item {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 142px;
  min-height: 58px;
  transform: translate(-50%, -50%) translate(var(--wheel-x), var(--wheel-y));
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 10px 12px;
  border: 1px solid var(--line, rgba(195, 209, 211, .24));
  border-radius: 7px;
  color: var(--text-primary, #eef1ef);
  background: rgba(28, 43, 50, .96);
  box-shadow: 0 8px 20px rgba(0, 0, 0, .24);
  text-align: left;
  pointer-events: none;
}

.quick-shout-wheel__item.is-selected {
  color: #161b1c;
  border-color: rgba(255, 221, 148, .85);
  background: var(--accent, #e4b858);
  box-shadow: 0 0 0 3px rgba(228, 184, 88, .2), 0 9px 28px rgba(0, 0, 0, .38);
}

.quick-shout-wheel__index {
  color: var(--accent, #e4b858);
  font-size: 10px;
  font-weight: 800;
  letter-spacing: .08em;
}

.is-selected .quick-shout-wheel__index {
  color: rgba(22, 27, 28, .7);
}

.quick-shout-wheel__label {
  overflow: hidden;
  font-size: 12px;
  font-weight: 650;
  line-height: 1.25;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.quick-shout-wheel__center {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 132px;
  height: 132px;
  transform: translate(-50%, -50%);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border: 1px solid rgba(228, 184, 88, .3);
  border-radius: 50%;
  background: rgba(8, 13, 16, .94);
  text-align: center;
}

.quick-shout-wheel__eyebrow {
  color: var(--accent, #e4b858);
  font-size: 8px;
  font-weight: 800;
  letter-spacing: .14em;
}

.quick-shout-wheel__center strong {
  font-size: 16px;
  letter-spacing: .04em;
}

.quick-shout-wheel__center small {
  color: var(--text-secondary, #aebbbc);
  font-size: 10px;
}

.quick-shout-wheel__cursor {
  position: absolute;
  width: 11px;
  height: 11px;
  transform: translate(-50%, -50%);
  border: 2px solid #172025;
  border-radius: 50%;
  background: #fff1bd;
  box-shadow: 0 0 0 2px rgba(255, 241, 189, .35);
}
</style>
