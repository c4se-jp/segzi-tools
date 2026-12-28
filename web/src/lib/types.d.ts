export type CompoundReplacement = {
  source: string;
  target: string;
  count: number;
};

export type ConversionReport = {
  unresolved_ambiguous_characters: Array<{
    character: string;
    count: number;
    candidates: string[];
  }>;
  boundary_skipped_compound_replacements: CompoundReplacement[];
  unresolved_bunka_replacements: CompoundReplacement[];
};

export type ConversionResponse = {
  result: string;
  report: ConversionReport;
};
