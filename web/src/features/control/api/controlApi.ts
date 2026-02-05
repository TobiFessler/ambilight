import { baseApi } from "@/app/api/baseApi"
import type {
  StatusResponse,
  SuccessResponse,
  PowerRequest,
  BrightnessRequest,
  SolidColorRequest,
  ModeRequest,
} from "./types"

export const controlApi = baseApi.injectEndpoints({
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
    setStandingDesk: builder.mutation<SuccessResponse, { enabled: boolean }>({
      query: (body) => ({
        url: "/standing-desk",
        method: "POST",
        body,
      }),
      invalidatesTags: ["Status"],
    }),
    releaseSerial: builder.mutation<SuccessResponse, void>({
      query: () => ({
        url: "/serial/release",
        method: "POST",
      }),
      invalidatesTags: ["Status"],
    }),
    acquireSerial: builder.mutation<SuccessResponse, void>({
      query: () => ({
        url: "/serial/acquire",
        method: "POST",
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
  useSetStandingDeskMutation,
  useReleaseSerialMutation,
  useAcquireSerialMutation,
} = controlApi
