import * as React from "react";
import { cn } from "@/lib/utils";

interface DragZoneProps extends Omit<React.HTMLAttributes<HTMLDivElement>, 'onDrag'> {
  onDrag?: (deltaX: number, deltaY: number) => void;
  onDragStart?: () => void;
  onDragEnd?: () => void;
}

const DragZone = React.forwardRef<HTMLDivElement, DragZoneProps>(
  ({ className, onDrag, onDragStart, onDragEnd, ...props }, ref) => {
    const [isDragging, setIsDragging] = React.useState(false);
    const [startPos, setStartPos] = React.useState({ x: 0, y: 0 });

    const handleMouseDown = React.useCallback((e: React.MouseEvent) => {
      setIsDragging(true);
      setStartPos({ x: e.clientX, y: e.clientY });
      onDragStart?.();
      e.preventDefault();
    }, [onDragStart]);

    const handleMouseMove = React.useCallback((e: MouseEvent) => {
      if (!isDragging) return;
      
      const deltaX = e.clientX - startPos.x;
      const deltaY = e.clientY - startPos.y;
      onDrag?.(deltaX, deltaY);
    }, [isDragging, startPos, onDrag]);

    const handleMouseUp = React.useCallback(() => {
      if (isDragging) {
        setIsDragging(false);
        onDragEnd?.();
      }
    }, [isDragging, onDragEnd]);

    React.useEffect(() => {
      if (isDragging) {
        document.addEventListener('mousemove', handleMouseMove);
        document.addEventListener('mouseup', handleMouseUp);
        
        return () => {
          document.removeEventListener('mousemove', handleMouseMove);
          document.removeEventListener('mouseup', handleMouseUp);
        };
      }
    }, [isDragging, handleMouseMove, handleMouseUp]);

    return (
      <div
        ref={ref}
        className={cn(
          "flex items-center justify-center w-6 h-full hover:bg-muted/50 transition-colors cursor-grab active:cursor-grabbing rounded-r-md",
          isDragging && "bg-muted/60",
          className
        )}
        onMouseDown={handleMouseDown}
        {...props}
      >
        {/* Drag handle dots */}
        <div className="flex flex-col gap-1">
          <div className="flex gap-1">
            <div className="w-1 h-1 rounded-full bg-muted-foreground/40" />
            <div className="w-1 h-1 rounded-full bg-muted-foreground/40" />
          </div>
          <div className="flex gap-1">
            <div className="w-1 h-1 rounded-full bg-muted-foreground/40" />
            <div className="w-1 h-1 rounded-full bg-muted-foreground/40" />
          </div>
        </div>
      </div>
    );
  }
);

DragZone.displayName = "DragZone";

export { DragZone };
