import { useState, useEffect } from "react";
import { ReportViewer } from "@codemod.com/report-ui";
import type { ExecutionReport } from "@codemod.com/report-ui";
import { FeedbackButton } from "./components/feedback-button";
import { RegistryButton } from "./components/registry-button";
import { ShareButton } from "./components/share-button";
import { apiGet, MISSING_TOKEN_MESSAGE } from "./api";

type LocalExecutionReport = ExecutionReport & {
  registryLinkUrl?: string;
};

export function App() {
  const [report, setReport] = useState<LocalExecutionReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    async function loadReport() {
      try {
        const embedded = (window as any).__REPORT_DATA__;
        if (embedded) {
          setReport(embedded);
          return;
        }

        const resp = await apiGet("/api/report");
        if (resp.status === 401) throw new Error(MISSING_TOKEN_MESSAGE);
        if (!resp.ok) throw new Error(`Failed to load report: ${resp.status}`);
        const data = (await resp.json()) as LocalExecutionReport;
        setReport(data);
      } catch (e: any) {
        setError(e.message || "Failed to load report");
      }
    }
    loadReport();
  }, []);

  if (error) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center text-destructive">
          <h2 className="text-lg font-semibold mb-2">Failed to load report</h2>
          <p className="text-sm text-muted-foreground">{error}</p>
        </div>
      </div>
    );
  }

  if (!report) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-muted-foreground text-sm">Loading report...</div>
      </div>
    );
  }
  const registryLinkUrl = report.registryLinkUrl;
  return (
    <ReportViewer
      data={report}
      actions={
        <div className="flex flex-wrap items-center gap-2.5">
          {registryLinkUrl ? <RegistryButton url={registryLinkUrl} /> : null}
          <ShareButton report={report} />
          <FeedbackButton />
        </div>
      }
    />
  );
}
