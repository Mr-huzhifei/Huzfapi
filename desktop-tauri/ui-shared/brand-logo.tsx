import * as React from 'react'
import type { Branding } from './branding'

/** 默认 logo 用项目自带的 huzf 图标；品牌设置里上传的 Logo 优先，加载失败时回退。 */
export function BrandLogo({ branding, size = 32, className = '' }: { branding: Branding; size?: number; className?: string }) {
  const [failed, setFailed] = React.useState<string | null>(null)
  const custom = branding.logoUrl && branding.logoUrl !== failed ? branding.logoUrl : null
  return <img src={custom || 'assets/huzf-32.png'} alt='' aria-hidden='true' width={size} height={size}
    className={`block shrink-0 object-contain ${className}`} style={{ width: size, height: size }}
    onError={() => { if (custom) setFailed(custom) }} />
}
