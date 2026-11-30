import { useId } from 'react'
import { useTranslation } from 'react-i18next'

interface Props {
  value: string
  onChange: (value: string) => void
  onComplete: (code: string) => void
  disabled?: boolean
}

/**
 * Codice TOTP in un solo campo (meglio di sei caselle per tastiera, lettori di
 * schermo e incolla): solo cifre, invio automatico alla sesta.
 */
export default function OtpInput({ value, onChange, onComplete, disabled }: Props) {
  const { t } = useTranslation()
  const hintId = useId()
  return (
    <div className="field">
      <label htmlFor="otp-code">{t('auth.otp_group')}</label>
      <input
        id="otp-code"
        className="input otp-input"
        value={value}
        inputMode="numeric"
        autoComplete="one-time-code"
        pattern="[0-9]{6}"
        maxLength={6}
        aria-describedby={hintId}
        autoFocus
        disabled={disabled}
        onChange={(e) => {
          const digits = e.target.value.replace(/\D/g, '').slice(0, 6)
          onChange(digits)
          if (digits.length === 6) onComplete(digits)
        }}
      />
      <p id={hintId} className="hint">{t('auth.otp_hint')}</p>
    </div>
  )
}
