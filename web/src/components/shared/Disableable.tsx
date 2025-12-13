import type { ReactNode } from "react"

import { cn } from "@/lib/utils"

interface DisableableProps {
  disabled?: boolean
  children: ReactNode
  className?: string
}

export function Disableable({
  disabled,
  children,
  className,
}: DisableableProps) {
  return (
    <div className={cn(disabled && "opacity-50", className)}>{children}</div>
  )
}
