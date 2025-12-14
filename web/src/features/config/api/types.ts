// Constants for LED configuration
export const StartCorner = {
  TopLeft: "top_left",
  TopRight: "top_right",
  BottomLeft: "bottom_left",
  BottomRight: "bottom_right",
} as const

export type StartCorner = (typeof StartCorner)[keyof typeof StartCorner]

export const Direction = {
  Clockwise: "clockwise",
  CounterClockwise: "counter_clockwise",
} as const

export type Direction = (typeof Direction)[keyof typeof Direction]

// LED Configuration
export interface LedsConfigResponse {
  top: number
  right: number
  bottom: number
  left: number
  start_corner: StartCorner
  direction: Direction
}

export interface LedsConfigRequest {
  top: number
  right: number
  bottom: number
  left: number
  start_corner: StartCorner
  direction: Direction
}

// Display Configuration
export interface DisplayConfigResponse {
  enabled: boolean
  vendor_number: number | null
  model_number: number | null
  serial_number: number | null
}

export interface DisplayConfigRequest {
  enabled: boolean
  vendor_number: number | null
  model_number: number | null
  serial_number: number | null
}

// Display Info (from /api/displays)
export interface DisplayInfo {
  id: number
  name: string
  vendor_number: number
  model_number: number
  serial_number: number
  width: number
  height: number
  is_main: boolean
}

// Serial/Connection Configuration
export interface SerialPortInfo {
  path: string
}

export interface SerialConfigResponse {
  explicit_port: string | null
  port_patterns: string[]
  baud_rate: number
}

export interface SerialConfigRequest {
  explicit_port: string | null
}

// Generic
export interface SuccessResponse {
  success: boolean
  message?: string
}
