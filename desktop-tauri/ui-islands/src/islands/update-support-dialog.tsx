import { Button, Dialog, DialogBody, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@ui'
import { t } from '../i18n'

/** 赞赏统一走 Huzfapi 的赞助说明页，不在客户端内置上游作者的收款码。 */
const SPONSOR_URL = 'https://www.huzf.cn/sponsor.html'

export function SupportDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  return (
    <Dialog open={open} onOpenChange={next => { if (!next) onClose() }}>
      <DialogContent className='w-[min(680px,calc(100vw-48px))]'>
        <DialogHeader>
          <DialogTitle>{t('支持作者')}</DialogTitle>
        </DialogHeader>
        <DialogBody>
          <DialogDescription className='support-intro'>
            {t('Huzfapi 一直在更新，是因为有人在背后持续投入。如果它帮到了你，欢迎通过赞助页支持作者。')}
          </DialogDescription>
          <div className='support-codes'>
            <Button
              id='btn-open-sponsor'
              type='button'
              size='sm'
              variant='outline'
              data-external={SPONSOR_URL}
              title={t('在浏览器中打开赞助页')}
            >
              {t('打开赞助页')}
            </Button>
          </div>
          <p className='support-note'>
            {t('赞赏完全自愿，不解锁任何功能，也不影响正常使用。')}
          </p>
        </DialogBody>
      </DialogContent>
    </Dialog>
  )
}
