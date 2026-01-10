import { PowerIcon } from "@/components/shared/icons"
import { Switch } from "@/components/ui/switch"
import { Label } from "@/components/ui/label"
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip"
import { useSetPowerMutation } from "../api/controlApi"

interface PowerToggleProps {
  enabled: boolean
  serialReleaseRequested?: boolean
}

export function PowerToggle({ enabled, serialReleaseRequested }: PowerToggleProps) {
  const [setPower, { isLoading }] = useSetPowerMutation()

  const handleToggle = (checked: boolean) => {
    void setPower({ enabled: checked })
  }

  // Disable turning ON if serial is released (user must reconnect first)
  const cannotTurnOn = !enabled && serialReleaseRequested

  const switchElement = (
    <Switch
      id="power-switch"
      checked={enabled}
      onCheckedChange={handleToggle}
      disabled={isLoading || cannotTurnOn}
    />
  )

  return (
    <div className="flex items-center justify-between">
      <div className="flex items-center gap-2">
        <PowerIcon
          className={`h-5 w-5 ${enabled ? "text-[var(--primary)]" : "text-[var(--muted-foreground)]"}`}
        />
        <Label htmlFor="power-switch" className="text-base">
          Power
        </Label>
      </div>
      {cannotTurnOn ? (
        <Tooltip>
          <TooltipTrigger asChild>
            <span>{switchElement}</span>
          </TooltipTrigger>
          <TooltipContent>
            Reconnect serial port in Settings first
          </TooltipContent>
        </Tooltip>
      ) : (
        switchElement
      )}
    </div>
  )
}
