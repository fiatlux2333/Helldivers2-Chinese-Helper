export const defaults = { key: 'ShiftRight', size: 520, radius: 188, rotation: 0, width: 100, height: 48, opacity: 94, sensitivity: 0.24 }
export type WheelOptions = typeof defaults
export const wheelKeys = ['ShiftRight', 'ShiftLeft', 'Backquote', 'Tab', 'Space',
  ...Array.from('ABCDEFGHIJKLMNOPQRSTUVWXYZ', c => 'Key' + c),
  ...Array.from('0123456789', c => 'Digit' + c),
  ...Array.from({ length: 12 }, (_, i) => 'F' + (i + 1))]
export function keyLabel(key: string) {
  return key === 'ShiftRight' ? '右 Shift' : key === 'ShiftLeft' ? '左 Shift' : key.replace(/^(Key|Digit)/, '')
}
export const controls = [
  ['size','轮盘直径',320,800,10,'px'], ['radius','短语环半径',166,208,2,'px'],
  ['rotation','起始角度',-180,180,5,'°'], ['width','短语块宽度',60,120,2,'px'],
  ['height','短语块高度',38,64,2,'px'], ['opacity','不透明度',20,100,1,'%'],
  ['sensitivity','鼠标灵敏度',0.08,0.8,0.04,'×'],
] as const
