
# ContentArchiveManifest


## Properties

Name | Type
------------ | -------------
`created_at` | string
`file_checksums` | [Array&lt;FileChecksum&gt;](FileChecksum.md)
`include_attachments` | boolean
`pack_mode` | string
`producer` | string
`project_keys` | Array&lt;string&gt;
`schema_version` | string
`scope` | string

## Example

```typescript
import type { ContentArchiveManifest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "file_checksums": null,
  "include_attachments": null,
  "pack_mode": null,
  "producer": null,
  "project_keys": null,
  "schema_version": null,
  "scope": null,
} satisfies ContentArchiveManifest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ContentArchiveManifest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


