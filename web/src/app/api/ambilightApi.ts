import { createApi, fetchBaseQuery } from "@reduxjs/toolkit/query/react"

export interface StatusResponse {
  enabled: boolean
  mode: string
  brightness: number
  solid_color: {
    r: number
    g: number
    b: number
  }
  serial_connected: boolean
  display_connected: boolean
}

export interface SuccessResponse {
  success: boolean
  message?: string
}

export interface PowerRequest {
  enabled: boolean
}

export interface BrightnessRequest {
  value: number
}

export interface SolidColorRequest {
  r: number
  g: number
  b: number
}

export interface ModeRequest {
  mode: "ambilight" | "solid"
}

export const ambilightApi = createApi({
  reducerPath: "ambilightApi",
  baseQuery: fetchBaseQuery({ baseUrl: "/api" }),
  tagTypes: ["Status"],
  endpoints: (builder) => ({
    getStatus: builder.query<StatusResponse, void>({
      query: () => "/status",
      providesTags: ["Status"],
    }),
    setPower: builder.mutation<SuccessResponse, PowerRequest>({
      query: (body) => ({
        url: "/power",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Status"],
    }),
    setBrightness: builder.mutation<SuccessResponse, BrightnessRequest>({
      query: (body) => ({
        url: "/brightness",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Status"],
    }),
    setSolidColor: builder.mutation<SuccessResponse, SolidColorRequest>({
      query: (body) => ({
        url: "/solid-color",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Status"],
    }),
    setMode: builder.mutation<SuccessResponse, ModeRequest>({
      query: (body) => ({
        url: "/mode",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Status"],
    }),
  }),
})

export const {
  useGetStatusQuery,
  useSetPowerMutation,
  useSetBrightnessMutation,
  useSetSolidColorMutation,
  useSetModeMutation,
} = ambilightApi
