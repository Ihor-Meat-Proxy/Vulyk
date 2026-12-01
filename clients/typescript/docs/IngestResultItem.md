
# IngestResultItem

Legacy/simple bulk item used by MCP-friendly `POST .../results`.

## Properties

Name | Type
------------ | -------------
`automation_id` | string
`case_id` | string
`case_key` | string
`duration_ms` | number
`external_id` | string
`message` | string
`raw` | any
`source` | string
`status` | string

## Example

```typescript
import type { IngestResultItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "case_id": null,
  "case_key": null,
  "duration_ms": null,
  "external_id": null,
  "message": null,
  "raw": null,
  "source": null,
  "status": null,
} satisfies IngestResultItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as IngestResultItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


