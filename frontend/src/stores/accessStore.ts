import { create } from 'zustand'
import { persist } from 'zustand/middleware'

interface AccessStore {
  /** Access code needed to create events, remembered once validated */
  code?: string

  setCode: (code: string) => void
  clearCode: () => void
}

const useAccessStore = create<AccessStore>()(persist(
  set => ({
    code: undefined,

    setCode: code => set({ code }),
    clearCode: () => set({ code: undefined }),
  }),
  { name: 'creneau-access' },
))

export default useAccessStore
