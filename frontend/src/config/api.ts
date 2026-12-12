// TODO: Potentially write a simple rust crate that generates these from the OpenAPI spec

import { z } from 'zod'

// In the browser, requests go through the Next.js server's `/api` proxy (see next.config.js).
// On the server, the API is called directly.
const API_URL = process.env.API_URL ?? 'http://127.0.0.1:3000'
const apiUrl = (path: string) => typeof window === 'undefined' ? `${API_URL}${path}` : `/api${path}`

export const EventInput = z.object({
  name: z.string().optional(),
  times: z.string().array(),
  timezone: z.string(),
  notification_email: z.string().optional(),
  language: z.string().optional(),
})
export type EventInput = z.infer<typeof EventInput>

export const EventResponse = z.object({
  id: z.string(),
  name: z.string(),
  times: z.string().array(),
  timezone: z.string(),
  created_at: z.number(),
})
export type EventResponse = z.infer<typeof EventResponse>

export const PersonInput = z.object({
  availability: z.string().array(),
})
export type PersonInput = z.infer<typeof PersonInput>

export const PersonResponse = z.object({
  name: z.string(),
  availability: z.string().array(),
  created_at: z.number(),
})
export type PersonResponse = z.infer<typeof PersonResponse>

export const AccessResponse = z.object({
  required: z.boolean(),
  valid: z.boolean(),
})
export type AccessResponse = z.infer<typeof AccessResponse>

export const StatsResponse = z.object({
  event_count: z.number(),
  person_count: z.number(),
  version: z.string(),
})
export type StatsResponse = z.infer<typeof StatsResponse>

const get = async <S extends z.Schema>(url: string, schema: S, auth?: string, nextOptions?: NextFetchRequestConfig, extraHeaders?: Record<string, string>): Promise<ReturnType<S['parse']>> => {
  const res = await fetch(apiUrl(url), {
    headers: {
      ...auth && { Authorization: `Bearer ${auth}` },
      ...extraHeaders,
    },
    next: nextOptions,
  })
    .catch(console.warn)
  if (!res?.ok) throw res
  return schema.parse(await res.json())
}

const post = async <S extends z.Schema>(url: string, schema: S, input: unknown, auth?: string, method = 'POST', extraHeaders?: Record<string, string>): Promise<ReturnType<S['parse']>> => {
  const res = await fetch(apiUrl(url), {
    method,
    headers: {
      'Content-Type': 'application/json',
      ...auth && { Authorization: `Bearer ${auth}` },
      ...extraHeaders,
    },
    body: JSON.stringify(input),
  })
    .catch(console.warn)
  if (!res?.ok) throw res
  return schema.parse(await res.json())
}

const accessHeaders = (accessCode?: string) => accessCode ? { 'X-Access-Code': accessCode } : undefined

// Get
export const checkAccess = (accessCode?: string) => get('/access', AccessResponse, undefined, { revalidate: 0 }, accessHeaders(accessCode))
export const getStats = () => get('/stats', StatsResponse, undefined, { revalidate: 60 })
export const getEvent = (eventId: string) => get(`/event/${eventId}`, EventResponse)
export const getPeople = (eventId: string) => get(`/event/${eventId}/people`, PersonResponse.array())
export const getPerson = (eventId: string, personName: string, password?: string) => get(`/event/${eventId}/people/${personName}`, PersonResponse, password && btoa(password))

// Post
export const createEvent = (input: EventInput, accessCode?: string) => post('/event', EventResponse, EventInput.parse(input), undefined, 'POST', accessHeaders(accessCode))
export const updatePerson = (eventId: string, personName: string, input: PersonInput, password?: string) => post(`/event/${eventId}/people/${personName}`, PersonResponse, PersonInput.parse(input), password && btoa(password), 'PATCH')
