import { Label } from "@/components/ui/label"
import { Button } from "@/components/ui/button"
import { UsbIcon } from "@/components/shared/icons"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { useGetSerialPortsQuery } from "../api/configApi"
import {
  useGetStatusQuery,
  useReleaseSerialMutation,
  useAcquireSerialMutation,
} from "@/features/control/api/controlApi"
import type { SerialConfigRequest } from "../api/types"

interface ConnectionConfigTabProps {
  config: SerialConfigRequest
  onChange: (updates: Partial<SerialConfigRequest>) => void
}

export function ConnectionConfigTab({
  config,
  onChange,
}: ConnectionConfigTabProps) {
  const { data: ports, isLoading } = useGetSerialPortsQuery()
  const { data: status } = useGetStatusQuery()
  const [releaseSerial, { isLoading: isReleasing }] = useReleaseSerialMutation()
  const [acquireSerial, { isLoading: isAcquiring }] = useAcquireSerialMutation()

  const handlePortSelect = (value: string) => {
    if (value === "auto") {
      onChange({ explicit_port: null })
    } else {
      onChange({ explicit_port: value })
    }
  }

  const isSerialLoading = isReleasing || isAcquiring
  const isReleased = status?.serial_release_requested ?? false

  const handleSerialToggle = () => {
    if (isReleased) {
      void acquireSerial()
    } else {
      void releaseSerial()
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-col gap-2">
        <Label>Serial Port</Label>
        <p className="text-xs text-[var(--muted-foreground)]">
          Select the port your LED controller is connected to, or use
          auto-detection.
        </p>
        <Select
          value={config.explicit_port ?? "auto"}
          onValueChange={handlePortSelect}
          disabled={isLoading}
        >
          <SelectTrigger className="py-6 px-4">
            <SelectValue placeholder="Select a port..." />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="auto">
              <div className="flex flex-col">
                <span>Auto-detect</span>
                <span className="text-xs">
                  Automatically find the controller
                </span>
              </div>
            </SelectItem>
            {ports?.map((port) => (
              <SelectItem key={port.path} value={port.path}>
                {port.path}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      {config.explicit_port && (
        <p className="text-sm text-[var(--muted-foreground)]">
          Using fixed port: {config.explicit_port}
        </p>
      )}

      {!config.explicit_port && (
        <p className="text-sm text-[var(--muted-foreground)]">
          Auto-detection searches for ports matching common USB serial patterns.
        </p>
      )}

      <div className="border-t border-[var(--border)] pt-4">
        <div className="flex flex-col gap-2">
          <Label>Firmware Update</Label>
          <p className="text-xs text-[var(--muted-foreground)]">
            Release the serial port to flash new firmware to your microcontroller.
            {!isReleased && " This will turn off the LEDs."}
          </p>
          <div className="flex items-center justify-between mt-2">
            <div className="flex items-center gap-2">
              <UsbIcon
                className={`h-4 w-4 ${isReleased ? "text-[var(--muted-foreground)]" : "text-[var(--primary)]"}`}
              />
              <span className="text-sm">
                {isReleased ? "Port released" : "Port in use"}
              </span>
            </div>
            <Button
              variant={isReleased ? "default" : "outline"}
              size="sm"
              onClick={handleSerialToggle}
              disabled={isSerialLoading}
            >
              {isReleased ? "Reconnect" : "Release Port"}
            </Button>
          </div>
        </div>
      </div>
    </div>
  )
}
