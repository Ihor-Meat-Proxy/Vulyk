
# BulkExportRequest


## Properties

Name | Type
------------ | -------------
`case_ids` | Array&lt;string&gt;
`locale` | string
`results` | number

## Example

```typescript
import type { BulkExportRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_ids": null,
  "locale": null,
  "results": null,
} satisfies BulkExportRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as BulkExportRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


