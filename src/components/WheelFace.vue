<script setup lang="ts">
import type { QuickShout } from '@/types/ipc'
import type { WheelOptions } from '@/wheel'
const props = defineProps<{ options: WheelOptions; phrases: QuickShout[]; selected: number }>()
function position(i: number) {
  const angle = (i / props.phrases.length + props.options.rotation / 360) * Math.PI * 2
  const r = props.options.radius
  const width = Math.min(props.options.width, 510 - 2 * r, props.phrases.length > 8 ? 86 : 120)
  return { left: 260 + r * Math.sin(angle) + 'px', top: 260 - r * Math.cos(angle) + 'px',
    width: width + 'px', height: props.options.height + 'px' }
}
</script>
<template>
  <div class="face" :style="{ opacity: options.opacity / 100 }">
    <div v-for="(item,i) in phrases" :key="i" class="tile" :class="{ picked: selected === i }" :style="position(i)">
      <small>{{ String(i+1).padStart(2,'0') }}</small><b>{{ item.label || item.message }}</b>
    </div>
    <div class="hub"><small>QUICK COMMS</small>
      <strong>{{ phrases[selected]?.label || '快捷喊话' }}</strong>
      <span>{{ selected < 0 ? '移向短语' : '松开发送' }}</span>
      <span v-if="selected >= 0" class="cancel-hint">移回中心取消</span>
    </div>
    <slot />
  </div>
</template>
<style scoped>
.face { width:520px; height:520px; position:relative; border-radius:50%; background:radial-gradient(circle,#11140f 20%,#171b14ec 21% 68%,#11140fbd 69%); box-shadow:inset 0 0 0 2px var(--line-strong); color:var(--text); }
.tile,.hub { position:absolute; transform:translate(-50%,-50%); display:grid; justify-items:center; align-content:center; gap:2px; background:var(--surface-raised); border:1px solid var(--line-strong); border-radius:7px; font-size:13px; }
.hub { left:50%; top:50%; width:154px; height:154px; border-radius:50%; gap:7px; background:#11140f; color:var(--text-secondary); }
small { color:var(--accent); letter-spacing:.13em; font-size:10px; font-weight:800; }
b,strong { max-width:90%; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
.cancel-hint { font-size:11px; line-height:1.3; white-space:nowrap; color:var(--text-muted); }
strong { font-size:17px; color:var(--text); }
.picked { background:var(--accent); border-color:var(--accent); color:#11140f; }
.picked small { color:inherit; }
</style>
