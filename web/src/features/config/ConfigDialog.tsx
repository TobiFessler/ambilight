import { useState } from "react"
import {
  LoaderIcon,
  LedsIcon,
  DisplayIcon,
  ConnectionIcon,
} from "@/components/shared/icons"
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from "@/components/ui/dialog"
import { Button } from "@/components/ui/button"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { LedsConfigTab } from "./components/LedsConfigTab"
import { DisplayConfigTab } from "./components/DisplayConfigTab"
import { ConnectionConfigTab } from "./components/ConnectionConfigTab"
import {
  useGetLedsConfigQuery,
  useGetDisplayConfigQuery,
  useGetSerialConfigQuery,
  useSetLedsConfigMutation,
  useSetDisplayConfigMutation,
  useSetSerialConfigMutation,
  useRestartMutation,
} from "./api/configApi"
import type {
  LedsConfigRequest,
  LedsConfigResponse,
  DisplayConfigRequest,
  DisplayConfigResponse,
  SerialConfigRequest,
  SerialConfigResponse,
} from "./api/types"

interface ConfigDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
}

export function ConfigDialog({ open, onOpenChange }: ConfigDialogProps) {
  const { data: ledsConfig, isLoading: ledsLoading } = useGetLedsConfigQuery(
    undefined,
    { skip: !open }
  )
  const { data: displayConfig, isLoading: displayLoading } =
    useGetDisplayConfigQuery(undefined, { skip: !open })
  const { data: serialConfig, isLoading: serialLoading } =
    useGetSerialConfigQuery(undefined, { skip: !open })

  const isLoading = ledsLoading || displayLoading || serialLoading
  const hasData = ledsConfig && displayConfig && serialConfig

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg max-h-[90dvh] !grid !grid-rows-[auto_1fr_auto]">
        <DialogHeader className="shrink-0">
          <DialogTitle>Configuration</DialogTitle>
          <DialogDescription>
            Configure LED strip layout and display settings. Changes require a
            restart to take effect.
          </DialogDescription>
        </DialogHeader>

        {isLoading || !hasData ? (
          <div className="flex items-center justify-center py-8">
            <LoaderIcon className="h-8 w-8 animate-spin text-[var(--primary)]" />
          </div>
        ) : (
          <ConfigForm
            key={open ? "open" : "closed"}
            ledsConfig={ledsConfig}
            displayConfig={displayConfig}
            serialConfig={serialConfig}
            onClose={() => {
              onOpenChange(false)
            }}
          />
        )}
      </DialogContent>
    </Dialog>
  )
}

// Separate component that only mounts when data is available
// Using key prop on parent ensures fresh state on each open
interface ConfigFormProps {
  ledsConfig: LedsConfigResponse
  displayConfig: DisplayConfigResponse
  serialConfig: SerialConfigResponse
  onClose: () => void
}

function ConfigForm({
  ledsConfig,
  displayConfig,
  serialConfig,
  onClose,
}: ConfigFormProps) {
  const [setLedsConfig, { isLoading: savingLeds }] = useSetLedsConfigMutation()
  const [setDisplayConfig, { isLoading: savingDisplay }] =
    useSetDisplayConfigMutation()
  const [setSerialConfig, { isLoading: savingSerial }] =
    useSetSerialConfigMutation()
  const [restart, { isLoading: restarting }] = useRestartMutation()

  // Initialize directly from props - no useEffect needed
  const [ledsForm, setLedsForm] = useState<LedsConfigRequest>({
    top: ledsConfig.top,
    right: ledsConfig.right,
    bottom: ledsConfig.bottom,
    left: ledsConfig.left,
    start_corner: ledsConfig.start_corner,
    direction: ledsConfig.direction,
  })

  const [displayForm, setDisplayForm] = useState<DisplayConfigRequest>({
    enabled: displayConfig.enabled,
    vendor_number: displayConfig.vendor_number,
    model_number: displayConfig.model_number,
    serial_number: displayConfig.serial_number,
  })

  const [serialForm, setSerialForm] = useState<SerialConfigRequest>({
    explicit_port: serialConfig.explicit_port,
  })

  const [hasChanges, setHasChanges] = useState(false)
  const isSaving = savingLeds || savingDisplay || savingSerial || restarting

  const handleLedsChange = (updates: Partial<LedsConfigRequest>) => {
    setLedsForm((prev) => ({ ...prev, ...updates }))
    setHasChanges(true)
  }

  const handleDisplayChange = (updates: Partial<DisplayConfigRequest>) => {
    setDisplayForm((prev) => ({ ...prev, ...updates }))
    setHasChanges(true)
  }

  const handleSerialChange = (updates: Partial<SerialConfigRequest>) => {
    setSerialForm((prev) => ({ ...prev, ...updates }))
    setHasChanges(true)
  }

  const handleSaveAndRestart = () => {
    void (async () => {
      try {
        await setLedsConfig(ledsForm).unwrap()
        await setDisplayConfig(displayForm).unwrap()
        await setSerialConfig(serialForm).unwrap()
        await restart().unwrap()
      } catch (error) {
        console.error("Failed to save config:", error)
      }
    })()
  }

  return (
    <>
      <div className="min-h-0 overflow-hidden">
        <Tabs defaultValue="leds" className="h-full flex flex-col">
          <TabsList className="grid w-full grid-cols-3 shrink-0">
            <TabsTrigger value="leds" className="gap-1.5">
              <LedsIcon className="h-4 w-4" />
              LEDs
            </TabsTrigger>
            <TabsTrigger value="display" className="gap-1.5">
              <DisplayIcon className="h-4 w-4" />
              Display
            </TabsTrigger>
            <TabsTrigger value="connection" className="gap-1.5">
              <ConnectionIcon className="h-4 w-4" />
              Connection
            </TabsTrigger>
          </TabsList>
          <TabsContent value="leds" className="mt-4 min-h-0 overflow-y-auto data-[state=active]:flex-1">
            <LedsConfigTab config={ledsForm} onChange={handleLedsChange} />
          </TabsContent>
          <TabsContent value="display" className="mt-4 min-h-0 overflow-y-auto data-[state=active]:flex-1">
            <DisplayConfigTab
              config={displayForm}
              onChange={handleDisplayChange}
            />
          </TabsContent>
          <TabsContent value="connection" className="mt-4 min-h-0 overflow-y-auto data-[state=active]:flex-1">
            <ConnectionConfigTab
              config={serialForm}
              onChange={handleSerialChange}
            />
          </TabsContent>
        </Tabs>
      </div>

      <DialogFooter className="shrink-0 pt-4">
        <Button variant="outline" onClick={onClose} disabled={isSaving}>
          Cancel
        </Button>
        <Button
          onClick={handleSaveAndRestart}
          disabled={!hasChanges || isSaving}
        >
          {isSaving ? (
            <>
              <LoaderIcon className="mr-2 h-4 w-4 animate-spin" />
              Saving...
            </>
          ) : (
            "Save & Restart"
          )}
        </Button>
      </DialogFooter>
    </>
  )
}
