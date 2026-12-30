import { useCallback, useEffect, useRef, useState } from "react";

import { fetchSystemHealth } from "@/features/health/api/healthApi";
import type { HealthCheckResponse } from "@/features/health/types/health";
import { TauriCommandError } from "@/shared/types/api";

export interface UseHealthCheckResult {
  readonly data: HealthCheckResponse | null;
  readonly error: TauriCommandError | null;
  readonly isLoading: boolean;
  readonly recheck: () => void;
}

export function useHealthCheck(): UseHealthCheckResult {
  const [data, setData] = useState<HealthCheckResponse | null>(null);
  const [error, setError] = useState<TauriCommandError | null>(null);
  const [isLoading, setIsLoading] = useState<boolean>(true);
  const counterRef = useRef<number>(0);
  const activeRequestRef = useRef<number>(0);

  const runHealthCheck = useCallback(async () => {
    counterRef.current += 1;
    const sequence = counterRef.current;
    activeRequestRef.current = sequence;

    setIsLoading(true);
    setError(null);

    try {
      const requestId = `hc_${Date.now()}_${sequence}`;
      const result = await fetchSystemHealth({ requestId });

      if (activeRequestRef.current === sequence) {
        setData(result);
        setError(null);
      }
    } catch (err: unknown) {
      if (activeRequestRef.current === sequence) {
        const normalized =
          err instanceof TauriCommandError
            ? err
            : new TauriCommandError(
                "UNKNOWN_ERROR",
                "Unable to verify backend and database status.",
              );
        setData(null);
        setError(normalized);
      }
    } finally {
      if (activeRequestRef.current === sequence) {
        setIsLoading(false);
      }
    }
  }, []);

  useEffect(() => {
    void runHealthCheck();

    return () => {
      activeRequestRef.current += 1;
    };
  }, [runHealthCheck]);

  const recheck = useCallback(() => {
    void runHealthCheck();
  }, [runHealthCheck]);

  return {
    data,
    error,
    isLoading,
    recheck,
  };
}
