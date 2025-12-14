import { PowerIcon } from "@/components/shared/icons"
import { Switch } from "@/components/ui/switch"
import { Label } from "@/components/ui/label"
import { useSetPowerMutation } from "../api/controlApi"

interface PowerToggleProps {
  enabled: boolean
}

export function PowerToggle({ enabled }: PowerToggleProps) {
  const [setPower, { isLoading }] = useSetPowerMutation()

  const handleToggle = (checked: boolean) => {
    void setPower({ enabled: checked })
  }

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
      <Switch
        id="power-switch"
        checked={enabled}
        onCheckedChange={handleToggle}
        disabled={isLoading}
      />
    </div>
  )
}
