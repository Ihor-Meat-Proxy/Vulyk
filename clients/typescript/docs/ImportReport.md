
# ImportReport


## Properties

Name | Type
------------ | -------------
`case_ids` | Array&lt;string&gt;
`created_cases` | number
`created_suites` | number
`importer_id` | string
`skipped` | number
`warnings` | Array&lt;string&gt;

## Example

```typescript
import type { ImportReport } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_ids": null,
  "created_cases": null,
  "created_suites": null,
  "importer_id": null,
  "skipped": null,
  "warnings": null,
} satisfies ImportReport

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ImportReport
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


