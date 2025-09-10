import * as React from "react";
import { cn } from "@/lib/utils";

interface MacOSBlurProps extends React.ComponentProps<"div"> {
  // No additional props needed - vibrancy is handled natively by macOS
}

function MacOSBlur({ 
  className, 
  ...props 
}: MacOSBlurProps) {
  return (
    <div
      className={cn(
        "relative overflow-hidden",
        "macos-vibrancy", // Use native vibrancy
        "macos-vibrancy-content", // Ensure text readability
        // Subtle styling that works with native blur
        "transition-all duration-200 ease-out",
        className
      )}
      {...props}
    />
  );
}

export { MacOSBlur };
