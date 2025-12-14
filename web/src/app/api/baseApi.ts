import { createApi, fetchBaseQuery } from "@reduxjs/toolkit/query/react"

export const baseApi = createApi({
  reducerPath: "api",
  baseQuery: fetchBaseQuery({ baseUrl: "/api" }),
  tagTypes: ["Status", "LedsConfig", "DisplayConfig", "Displays", "SerialConfig", "SerialPorts"],
  endpoints: () => ({}),
})
