import { useCallback, useState } from "react";
import { previewSource, toAppError, type Preview } from "../../lib/api";

export type PreviewState =
  | { status: "idle" }
  | { status: "loading" }
  | { status: "success"; preview: Preview }
  | { status: "error"; message: string };

export function useSourcePreview() {
  const [state, setState] = useState<PreviewState>({ status: "idle" });

  const preview = useCallback(async (url: string) => {
    setState({ status: "loading" });
    try {
      const result = await previewSource(url);
      setState({ status: "success", preview: result });
    } catch (error) {
      setState({ status: "error", message: toAppError(error).message });
    }
  }, []);

  return { state, preview };
}
