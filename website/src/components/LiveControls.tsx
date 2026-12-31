import React from 'react';
import styles from './LiveExample.module.css';

/** A control above the pictures. With `options` it is a drop-down whose value is the option's index. */
export type Param = {
  name: string;
  label: string;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  options?: string[];
};

export type SampleOption = {
  file: string;
  label: string;
};

/** How long one solution took, or why it could not run. */
export type Outcome = {ms: number} | {error: string};
export type ReadoutResult = {text: string; ms: number} | {error: string};

/** The caption of one output with its own time (or the reason it did not run). */
export function Caption({label, outcome}: {label: string; outcome?: Outcome}) {
  return (
    <figcaption>
      {label}
      {outcome && 'ms' in outcome && <span className={styles.timing}> · {outcome.ms} ms</span>}
      {outcome && 'error' in outcome && <span className={styles.failure}>{outcome.error}</span>}
    </figcaption>
  );
}

function Control({param, value, onChange}: {param: Param; value: number; onChange: (value: number) => void}) {
  const choose = (e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>) => onChange(Number(e.target.value));
  const field = param.options ? (
    <select value={value} onChange={choose}>
      {param.options.map((option, i) => (
        <option key={option} value={i}>
          {option}
        </option>
      ))}
    </select>
  ) : (
    <input type="range" min={param.min} max={param.max} step={param.step} value={value} onChange={choose} />
  );
  return (
    <label className={styles.control}>
      <span>
        {param.label}
        {!param.options && <strong> {value}</strong>}
      </span>
      {field}
    </label>
  );
}

function SamplePicker({
  samples,
  value,
  onChange,
}: {
  samples?: SampleOption[];
  value: string;
  onChange: (file: string) => void;
}) {
  if (!samples || samples.length <= 1) return null;
  return (
    <label className={styles.control}>
      <span>Sample image</span>
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {samples.map((s) => (
          <option key={s.file} value={s.file}>
            {s.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function ControlRow({
  params,
  values,
  onChange,
  leading,
}: {
  params: Param[];
  values: number[];
  onChange: (i: number, v: number) => void;
  leading?: React.ReactNode;
}) {
  return (
    <div className={styles.controls}>
      {leading}
      {params.map((param, index) => (
        <Control key={param.name} param={param} value={values[index]} onChange={(v) => onChange(index, v)} />
      ))}
    </div>
  );
}

export function ControlsSection({
  samples,
  activeSample,
  onSampleChange,
  params,
  altParams,
  label,
  alt,
  values,
  altValues,
  synced,
  onToggleSync,
  onChangeMain,
  onChangeAlt,
}: {
  samples?: SampleOption[];
  activeSample: string;
  onSampleChange: (file: string) => void;
  params: Param[];
  altParams?: Param[];
  label: string;
  alt?: {fn: string; label: string};
  values: number[];
  altValues: number[];
  synced: boolean;
  onToggleSync: (next: boolean) => void;
  onChangeMain: (i: number, v: number) => void;
  onChangeAlt: (i: number, v: number) => void;
}) {
  const picker = <SamplePicker samples={samples} value={activeSample} onChange={onSampleChange} />;
  if (!(altParams && alt)) {
    return <ControlRow params={params} values={values} onChange={onChangeMain} leading={picker} />;
  }
  return (
    <>
      <div className={styles.syncBar}>
        <label>
          <input type="checkbox" checked={synced} onChange={(e) => onToggleSync(e.target.checked)} /> Sync parameters
          between {label} and {alt.label}
        </label>
      </div>
      {synced ? (
        <ControlRow params={params} values={values} onChange={onChangeMain} leading={picker} />
      ) : (
        <>
          {samples && samples.length > 1 && <div className={styles.controls}>{picker}</div>}
          <div className={styles.splitControls}>
            <div className={styles.controlGroup}>
              <div className={styles.groupTitle}>{label}</div>
              <ControlRow params={params} values={values} onChange={onChangeMain} />
            </div>
            <div className={styles.controlGroup}>
              <div className={styles.groupTitle}>{alt.label}</div>
              <ControlRow params={altParams} values={altValues} onChange={onChangeAlt} />
            </div>
          </div>
        </>
      )}
    </>
  );
}

function ReadoutBody({result}: {result?: ReadoutResult}) {
  if (!result) return <>…</>;
  if ('error' in result) return <span className={styles.failure}>{result.error}</span>;
  return <>{result.text}</>;
}

function ReadoutCard({label, result}: {label: string; result?: ReadoutResult}) {
  return (
    <div className={styles.readoutCard}>
      <div className={styles.readoutHeader}>
        <strong>{label}</strong>
        {result && 'ms' in result && <span className={styles.timing}> · {result.ms} ms</span>}
      </div>
      <div className={styles.readoutValue}>
        <ReadoutBody result={result} />
      </div>
    </div>
  );
}

export function ReadoutCards({
  readoutSpec,
  altReadoutSpec,
  mainReadout,
  altReadout,
}: {
  readoutSpec?: {fn: string; label: string};
  altReadoutSpec?: {fn: string; label: string};
  mainReadout?: ReadoutResult;
  altReadout?: ReadoutResult;
}) {
  if (!readoutSpec) return null;
  if (!altReadoutSpec) {
    return (
      <p className={styles.readout}>
        <strong>{readoutSpec.label}:</strong> <ReadoutBody result={mainReadout} />
        {mainReadout && 'ms' in mainReadout && <span className={styles.timing}> · {mainReadout.ms} ms</span>}
      </p>
    );
  }
  return (
    <div className={styles.readoutGrid}>
      <ReadoutCard label={readoutSpec.label} result={mainReadout} />
      <ReadoutCard label={altReadoutSpec.label} result={altReadout} />
    </div>
  );
}

export function Footer({
  status,
  second,
  onFile,
  onReset,
}: {
  status: string;
  second: boolean;
  onFile: (f?: File) => void;
  onReset: () => void;
}) {
  return (
    <div className={styles.footer}>
      <label className={styles.upload}>
        Use your own image
        <input type="file" accept="image/*" onChange={(e) => onFile(e.target.files?.[0])} />
      </label>
      {second ? <span>(the second picture stays the sample)</span> : null}
      <button type="button" onClick={onReset}>
        Back to the sample
      </button>
      <span className={styles.status}>{status}. Your image never leaves this page.</span>
    </div>
  );
}
