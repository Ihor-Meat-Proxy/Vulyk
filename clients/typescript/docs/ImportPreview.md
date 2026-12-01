
# ImportPreview


## Properties

Name | Type
------------ | -------------
`cases` | [Array&lt;ImportCaseDraft&gt;](ImportCaseDraft.md)
`field_mapping` | [FieldMapping](FieldMapping.md)
`format` | string
`importer_id` | string
`total` | number
`warnings` | Array&lt;string&gt;

## Example

```typescript
import type { ImportPreview } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cases": null,
  "field_mapping": null,
  "format": null,
  "importer_id": null,
  "total": null,
  "warnings": null,
} satisfies ImportPreview

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ImportPreview
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


