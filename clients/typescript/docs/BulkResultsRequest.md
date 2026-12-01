
# BulkResultsRequest


## Properties

Name | Type
------------ | -------------
`dry_run` | boolean
`results` | [Array&lt;BulkResultItem&gt;](BulkResultItem.md)
`upsert` | boolean

## Example

```typescript
import type { BulkResultsRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "dry_run": null,
  "results": null,
  "upsert": null,
} satisfies BulkResultsRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as BulkResultsRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


