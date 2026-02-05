import {
  LoaderIcon,
  MonitorIcon,
  UsbIcon,
  SettingsIcon,
} from "@/components/shared/icons"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip"
import { Disableable } from "@/components/shared/Disableable"
import { useGetStatusQuery } from "./api/controlApi"
import { PowerToggle } from "./components/PowerToggle"
import { StandingDeskToggle } from "./components/StandingDeskToggle"
import { BrightnessSlider } from "./components/BrightnessSlider"
import { ColorPicker } from "./components/ColorPicker"
import { ModeSelector } from "./components/ModeSelector"

interface ControlPanelProps {
  onOpenConfig?: () => void
}

export function ControlPanel({ onOpenConfig }: ControlPanelProps) {
  const {
    data: statusData,
    isLoading,
    isError,
  } = useGetStatusQuery(undefined, {
    pollingInterval: 2000,
  })

  if (isLoading) {
    return (
      <Card className="w-full max-w-md">
        <CardContent className="flex items-center justify-center py-12">
          <LoaderIcon className="h-8 w-8 animate-spin text-[var(--primary)]" />
        </CardContent>
      </Card>
    )
  }

  if (isError || !statusData) {
    return (
      <Card className="w-full max-w-md">
        <CardContent className="py-12 text-center">
          <p className="text-[var(--destructive)]">
            Failed to connect to Ambilight service
          </p>
          <p className="mt-2 text-sm text-[var(--muted-foreground)]">
            Make sure the Rust backend is running on port 7865
          </p>
        </CardContent>
      </Card>
    )
  }

  const disabled = !statusData.enabled

  return (
    <Card className="w-full max-w-md">
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <span
            className={`h-2 w-2 rounded-full ${statusData.enabled ? "bg-[var(--primary)]" : "bg-[var(--destructive)]"}`}
          />
          Ambilight Control
          <div className="ml-auto flex items-center gap-2">
            <Tooltip>
              <TooltipTrigger>
                <MonitorIcon
                  className={`h-4 w-4 ${statusData.display_connected ? "text-white" : "text-gray-500"}`}
                />
              </TooltipTrigger>
              <TooltipContent>
                {statusData.display_connected
                  ? "Display connected"
                  : "Display not connected"}
              </TooltipContent>
            </Tooltip>
            <Tooltip>
              <TooltipTrigger>
                <UsbIcon
                  className={`h-4 w-4 ${statusData.serial_connected ? "text-white" : "text-gray-500"}`}
                />
              </TooltipTrigger>
              <TooltipContent>
                {statusData.serial_connected
                  ? "Microcontroller connected"
                  : "Microcontroller not connected"}
              </TooltipContent>
            </Tooltip>
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon"
                  className="h-6 w-6"
                  onClick={onOpenConfig}
                >
                  <SettingsIcon className="h-4 w-4" />
                </Button>
              </TooltipTrigger>
              <TooltipContent>Settings</TooltipContent>
            </Tooltip>
          </div>
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-6">
        <PowerToggle
          enabled={statusData.enabled}
          serialReleaseRequested={statusData.serial_release_requested}
        />

        <StandingDeskToggle enabled={statusData.standing_desk_mode} />

        <Disableable disabled={disabled}>
          <ModeSelector mode={statusData.mode} disabled={disabled} />
        </Disableable>

        <Disableable disabled={disabled}>
          <BrightnessSlider
            brightness={statusData.brightness}
            disabled={disabled}
          />
        </Disableable>

        {statusData.mode === "solid" && (
          <Disableable disabled={disabled}>
            <ColorPicker color={statusData.solid_color} disabled={disabled} />
          </Disableable>
        )}
      </CardContent>
    </Card>
  )
}
