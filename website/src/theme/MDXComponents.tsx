import MDXComponents from '@theme-original/MDXComponents';
import LiveExample from '@site/src/components/LiveExample';
import TemplateTrackExample from '@site/src/components/TemplateTrackExample';

// Guide pages use <LiveExample ... /> and <TemplateTrackExample ... /> without importing them.
export default {...MDXComponents, LiveExample, TemplateTrackExample};
