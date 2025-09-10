import { useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';

export const useWindowDrag = () => {
  const dragWindow = useCallback(async (deltaX: number, deltaY: number) => {
    try {
      await invoke('drag_window', { 
        deltaX: Math.round(deltaX), 
        deltaY: Math.round(deltaY) 
      });
    } catch (error) {
      console.error('Failed to drag window:', error);
    }
  }, []);

  return { dragWindow };
};
