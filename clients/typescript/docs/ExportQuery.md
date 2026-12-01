
# ExportQuery


## Properties

Name | Type
------------ | -------------
`assignee` | string
`folder` | string
`format` | string
`priority` | string
`q` | string
`report` | string
`run_id` | string
`sort` | string
`status` | string
`suite_id` | string

## Example

```typescript
import type { ExportQuery } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "assignee": null,
  "folder": null,
  "format": null,
  "priority": null,
  "q": null,
  "report": null,
  "run_id": null,
  "sort": null,
  "status": null,
  "suite_id": null,
} satisfies ExportQuery

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ExportQuery
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


