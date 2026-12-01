
# RunCaseResultExpand


## Properties

Name | Type
------------ | -------------
`case_id` | string
`comment_history` | [Array&lt;RunResultCommentEntry&gt;](RunResultCommentEntry.md)
`result_id` | string
`run_item_id` | string
`steps` | [Array&lt;RunResultStepRow&gt;](RunResultStepRow.md)

## Example

```typescript
import type { RunCaseResultExpand } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "comment_history": null,
  "result_id": null,
  "run_item_id": null,
  "steps": null,
} satisfies RunCaseResultExpand

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunCaseResultExpand
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


