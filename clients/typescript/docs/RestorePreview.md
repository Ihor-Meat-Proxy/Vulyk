
# RestorePreview


## Properties

Name | Type
------------ | -------------
`applied` | boolean
`conflicts` | [Array&lt;RestoreConflict&gt;](RestoreConflict.md)
`counts` | [RestoreCounts](RestoreCounts.md)
`custom_field_mappings` | [Array&lt;BackupFieldMapping&gt;](BackupFieldMapping.md)
`dry_run` | boolean
`mode` | string
`project_key` | string
`schema_version` | string
`warnings` | Array&lt;string&gt;

## Example

```typescript
import type { RestorePreview } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "applied": null,
  "conflicts": null,
  "counts": null,
  "custom_field_mappings": null,
  "dry_run": null,
  "mode": null,
  "project_key": null,
  "schema_version": null,
  "warnings": null,
} satisfies RestorePreview

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RestorePreview
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


