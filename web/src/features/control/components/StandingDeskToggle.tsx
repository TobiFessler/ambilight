import { StandingDeskIcon } from "@/components/shared/icons"
import { Switch } from "@/components/ui/switch"
import { Label } from "@/components/ui/label"
import { useSetStandingDeskMutation } from "../api/controlApi"

interface StandingDeskToggleProps {
  enabled: boolean
}

export function StandingDeskToggle({ enabled }: StandingDeskToggleProps) {
  const [setStandingDesk, { isLoading }] = useSetStandingDeskMutation()

  const handleToggle = (checked: boolean) => {
    void setStandingDesk({ enabled: checked })
  }

  return (
    <div className="flex items-center justify-between">
      <div className="flex items-center gap-2">
        <StandingDeskIcon
          className={`h-5 w-5 ${enabled ? "text-[var(--primary)]" : "text-[var(--muted-foreground)]"}`}
        />
        <Label htmlFor="standing-desk-switch" className="text-base">
          Standing Desk
        </Label>
      </div>
      <Switch
        id="standing-desk-switch"
        checked={enabled}
        onCheckedChange={handleToggle}
        disabled={isLoading}
      />
    </div>
  )
}
