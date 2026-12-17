export const defaults = { key: 'ShiftRight', size: 520, radius: 188, rotation: 0, width: 100, height: 48, opacity: 94, sensitivity: 0.24 }
export type WheelOptions = typeof defaults
const mouseLabels = ['鼠标左键', '鼠标中键', '鼠标右键', '鼠标侧键 1', '鼠标侧键 2']
const wheelKeys = [...mouseLabels.map((_, i) => 'Mouse' + i), 'Backquote', 'Tab', 'Space', 'Minus', 'Equal', 'BracketLeft', 'BracketRight',
  'Backslash', 'Semicolon', 'Quote', 'Comma', 'Period', 'Slash',
  ...Array.from('ABCDEFGHIJKLMNOPQRSTUVWXYZ', c => 'Key' + c),
  ...Array.from('0123456789', c => 'Digit' + c),
  ...Array.from({ length: 24 }, (_, i) => 'F' + (i + 1)),
  ...Array.from({ length: 10 }, (_, i) => 'Numpad' + i)]
export function validWheelKey(key: unknown): key is string {
  if (typeof key !== 'string') return false
  if (['ShiftRight', 'ShiftLeft', 'ControlLeft', 'ControlRight'].includes(key)) return true
  const parts = key.split('+')
  const code = parts.pop()!
  return wheelKeys.includes(code) && ['Ctrl', 'Alt', 'Shift'].filter(m => parts.includes(m)).join('+') === parts.join('+')
    && !parts.includes('')
}
export function wheelBinding(e: KeyboardEvent | MouseEvent) {
  const code = 'code' in e ? (/^F(1[3-9]|2[0-4])$/.test(e.key) ? e.key : e.code) : 'Mouse' + e.button
  const key = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', code].filter(Boolean).join('+')
  return !e.metaKey && validWheelKey(key) ? key : null
}
export function keyLabel(key: string) {
  if (/Mouse[0-4]$/.test(key)) return key.replace(/Mouse([0-4])$/, (_, i) => mouseLabels[Number(i)]!)
  if (key === 'ControlLeft') return '左 Ctrl'
  if (key === 'ControlRight') return '右 Ctrl'
  return key === 'ShiftRight' ? '右 Shift' : key === 'ShiftLeft' ? '左 Shift' : key.replace(/(^|\+)(Key|Digit)/, '$1')
}
export const controls = [
  ['size','轮盘直径',320,800,10,'px'], ['radius','短语环半径',166,208,2,'px'],
  ['rotation','起始角度',-180,180,5,'°'], ['width','短语块宽度',60,120,2,'px'],
  ['height','短语块高度',38,64,2,'px'], ['opacity','不透明度',20,100,1,'%'],
  ['sensitivity','鼠标灵敏度',0.08,0.8,0.04,'×'],
] as const
