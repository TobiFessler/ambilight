// Status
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
  serial_release_requested: boolean
  display_connected: boolean
  standing_desk_mode: boolean
}

// Generic responses
export interface SuccessResponse {
  success: boolean
  message?: string
}

// Requests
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
