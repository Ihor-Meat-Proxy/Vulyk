
# ImportPreviewRequest


## Properties

Name | Type
------------ | -------------
`content` | string
`field_mapping` | [FieldMapping](FieldMapping.md)
`format` | string
`importer_id` | string
`options` | any

## Example

```typescript
import type { ImportPreviewRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "content": null,
  "field_mapping": null,
  "format": null,
  "importer_id": null,
  "options": null,
} satisfies ImportPreviewRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ImportPreviewRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


