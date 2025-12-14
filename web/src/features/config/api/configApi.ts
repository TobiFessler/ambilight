import { baseApi } from "@/app/api/baseApi"
import type {
  LedsConfigResponse,
  LedsConfigRequest,
  DisplayConfigResponse,
  DisplayConfigRequest,
  DisplayInfo,
  SerialConfigResponse,
  SerialConfigRequest,
  SerialPortInfo,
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

    // Serial/Connection Configuration
    getSerialConfig: builder.query<SerialConfigResponse, void>({
      query: () => "/config/serial",
      providesTags: ["SerialConfig"],
    }),
    setSerialConfig: builder.mutation<SuccessResponse, SerialConfigRequest>({
      query: (body) => ({
        url: "/config/serial",
        method: "POST",
        body,
      }),
      invalidatesTags: ["SerialConfig"],
    }),

    // Available Serial Ports
    getSerialPorts: builder.query<SerialPortInfo[], void>({
      query: () => "/serial/ports",
      providesTags: ["SerialPorts"],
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
  useGetSerialConfigQuery,
  useSetSerialConfigMutation,
  useGetSerialPortsQuery,
  useRestartMutation,
} = configApi
