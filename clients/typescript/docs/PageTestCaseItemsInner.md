
# PageTestCaseItemsInner


## Properties

Name | Type
------------ | -------------
`automation_id` | string
`created_at` | Date
`custom_fields` | [Array&lt;CustomFieldValue&gt;](CustomFieldValue.md)
`description` | string
`external_key` | string
`id` | string
`key` | string
`precondition` | string
`priority` | string
`project_id` | string
`sort_order` | number
`status` | string
`suite_id` | string
`title` | string
`updated_at` | Date
`version` | number

## Example

```typescript
import type { PageTestCaseItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "created_at": null,
  "custom_fields": null,
  "description": null,
  "external_key": null,
  "id": null,
  "key": null,
  "precondition": null,
  "priority": null,
  "project_id": null,
  "sort_order": null,
  "status": null,
  "suite_id": null,
  "title": null,
  "updated_at": null,
  "version": null,
} satisfies PageTestCaseItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageTestCaseItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


