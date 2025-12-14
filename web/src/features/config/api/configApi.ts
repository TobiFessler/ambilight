import { baseApi } from "@/app/api/baseApi"
import type {
  LedsConfigResponse,
  LedsConfigRequest,
  DisplayConfigResponse,
  DisplayConfigRequest,
  DisplayInfo,
  SuccessResponse,
} from "./types"

export const configApi = baseApi.injectEndpoints({
  endpoints: (builder) => ({
    // LED Configuration
    getLedsConfig: builder.query<LedsConfigResponse, void>({
      query: () => "/config/leds",
      providesTags: ["LedsConfig"],
    }),
    setLedsConfig: builder.mutation<SuccessResponse, LedsConfigRequest>({
      query: (body) => ({
        url: "/config/leds",
        method: "POST",
        body,
      }),
      invalidatesTags: ["LedsConfig"],
    }),

    // Display Configuration
    getDisplayConfig: builder.query<DisplayConfigResponse, void>({
      query: () => "/config/display",
      providesTags: ["DisplayConfig"],
    }),
    setDisplayConfig: builder.mutation<SuccessResponse, DisplayConfigRequest>({
      query: (body) => ({
        url: "/config/display",
        method: "POST",
        body,
      }),
      invalidatesTags: ["DisplayConfig"],
    }),

    // Available Displays
    getDisplays: builder.query<DisplayInfo[], void>({
      query: () => "/displays",
      providesTags: ["Displays"],
    }),

    // Restart
    restart: builder.mutation<SuccessResponse, void>({
      query: () => ({
        url: "/restart",
        method: "POST",
      }),
    }),
  }),
})

export const {
  useGetLedsConfigQuery,
  useSetLedsConfigMutation,
  useGetDisplayConfigQuery,
  useSetDisplayConfigMutation,
  useGetDisplaysQuery,
  useRestartMutation,
} = configApi
