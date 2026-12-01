
# CreateResult


## Properties

Name | Type
------------ | -------------
`assignee` | string
`case_id` | string
`elapsed_ms` | number
`message` | string
`raw` | any
`run_item_id` | string
`source` | string
`status` | string
`steps` | [Array&lt;CreateResultStep&gt;](CreateResultStep.md)
`sync_run_item` | boolean

## Example

```typescript
import type { CreateResult } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "assignee": null,
  "case_id": null,
  "elapsed_ms": null,
  "message": null,
  "raw": null,
  "run_item_id": null,
  "source": null,
  "status": null,
  "steps": null,
  "sync_run_item": null,
} satisfies CreateResult

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateResult
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


