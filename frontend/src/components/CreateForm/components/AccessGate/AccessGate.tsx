'use client'

import { useState } from 'react'

import Button from '/src/components/Button/Button'
import { default as ErrorAlert } from '/src/components/Error/Error'
import TextField from '/src/components/TextField/TextField'
import { checkAccess } from '/src/config/api'
import { useTranslation } from '/src/i18n/client'
import useAccessStore from '/src/stores/accessStore'

interface AccessGateProps {
  /** Error to show initially, e.g. when a code from a link was wrong */
  initialError?: string
  onUnlock: () => void
}

/** Asks for the access code before allowing events to be created */
const AccessGate = ({ initialError, onUnlock }: AccessGateProps) => {
  const { t } = useTranslation('home')
  const setCode = useAccessStore(state => state.setCode)

  const [value, setValue] = useState('')
  const [isLoading, setIsLoading] = useState(false)
  const [error, setError] = useState(initialError)

  const onSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    const code = value.trim()
    if (!code) return

    setIsLoading(true)
    setError(undefined)
    try {
      const res = await checkAccess(code)
      if (res.valid) {
        setCode(code)
        onUnlock()
      } else {
        setError(t('form.access.invalid'))
      }
    } catch (e) {
      console.error(e)
      setError(t('form.errors.unknown'))
    } finally {
      setIsLoading(false)
    }
  }

  return <form onSubmit={onSubmit} style={{ marginBlockEnd: 60 }}>
    <TextField
      label={t('form.access.label')}
      description={t('form.access.sublabel')}
      name="accessCode"
      type="password"
      autoComplete="current-password"
      value={value}
      onChange={e => setValue(e.target.value)}
      required
    />

    <ErrorAlert onClose={() => setError(undefined)}>{error}</ErrorAlert>

    <Button type="submit" isLoading={isLoading} disabled={isLoading}>{t('form.access.button')}</Button>
  </form>
}

export default AccessGate
