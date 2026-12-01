
# ReviewQueueBulkItem


## Properties

Name | Type
------------ | -------------
`case_id` | string
`description` | string
`precondition` | string
`priority` | string
`steps` | [Array&lt;CreateStep&gt;](CreateStep.md)
`title` | string

## Example

```typescript
import type { ReviewQueueBulkItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "description": null,
  "precondition": null,
  "priority": null,
  "steps": null,
  "title": null,
} satisfies ReviewQueueBulkItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ReviewQueueBulkItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


