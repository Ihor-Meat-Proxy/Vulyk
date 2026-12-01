
# CreateCase


## Properties

Name | Type
------------ | -------------
`automation_id` | string
`description` | string
`external_key` | string
`key` | string
`precondition` | string
`priority` | string
`sort_order` | number
`status` | string
`steps` | [Array&lt;CreateStep&gt;](CreateStep.md)
`suite_id` | string
`tag_ids` | Array&lt;string&gt;
`tag_names` | Array&lt;string&gt;
`title` | string

## Example

```typescript
import type { CreateCase } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "description": null,
  "external_key": null,
  "key": null,
  "precondition": null,
  "priority": null,
  "sort_order": null,
  "status": null,
  "steps": null,
  "suite_id": null,
  "tag_ids": null,
  "tag_names": null,
  "title": null,
} satisfies CreateCase

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateCase
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


