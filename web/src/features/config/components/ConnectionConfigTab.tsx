import { Label } from "@/components/ui/label"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { useGetSerialPortsQuery } from "../api/configApi"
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

  const handlePortSelect = (value: string) => {
    if (value === "auto") {
      onChange({ explicit_port: null })
    } else {
      onChange({ explicit_port: value })
    }
  }

  return (
    <div className="flex flex-col gap-4">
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
    </div>
  )
}
